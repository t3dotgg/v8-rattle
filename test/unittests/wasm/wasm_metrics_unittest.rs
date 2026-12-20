// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-metrics-unittest.cc

use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, MaybeLocal};
use crate::include::v8_metrics::{
    GarbageCollectionBatchedEvents, GarbageCollectionFullCycle, GarbageCollectionFullMainThreadIncrementalMark,
    GarbageCollectionFullMainThreadIncrementalSweep, GarbageCollectionYoungCycle, Recorder, Recorder_ContextId,
    WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated, WasmModulesPerIsolate,
};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, JobHandle, JobHandle_vtable, PageAllocator, Platform,
    Platform_vtable, TaskPriority, TaskRunner, Task_vtable, ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::__hash_table::{__Cr_op_ne_T_T_abc4b, __hash_const_iterator_348c};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_Task_abff1, make_unique_T_712, unique_ptr_25f2, unique_ptr_74d9,
    unique_ptr_9fa1, unique_ptr_IdleTask, unique_ptr_InstantiationResultResolver, unique_ptr_JobHandle,
    unique_ptr_ScopedBlockingCall, unique_ptr_ScopedBoostablePriority,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_WasmModuleCompiled, vector_WasmModuleDecoded, vector_WasmModuleInstantiated};
use crate::lib::initializer_list::initializer_list;
use crate::lib::queue::queue_unique_ptr_Task;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::__Cr_unordered_set_MockJobHandle_ptr_7b2e9;
use crate::src::base::logging::{CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_100d3};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::ThreadTicks;
use crate::src::base::unique_array::{UniqueArray, UniqueCopyOf_ZoneBuffer};
use crate::src::builtins::copies::src::base::logging::CmpLEImpl_i32_isize;
use crate::src::copies::base::logging::CmpLTImpl_i32_usize;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::NewDefaultJobHandle;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String_;
use crate::src::objects::union::JSAny;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::{CompilationResultResolver, GetWasmEngine, InstantiationResultResolver, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject};
use crate::src::wasm::wasm_opcodes::{kExprEnd, kExprI32Const};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::unittests::copies::lib::__memory::shared_ptr::{
    __Cr_make_shared_MockTaskRunner_0_684_9262b, make_shared_CompileResolver_d169, make_shared_MetricsRecorder_0,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_MockJobHandle_9a0c;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_48877, __Cr_source_location___impl_value_9d921,
    __Cr_source_location___impl_value_aec96, __Cr_source_location___impl_value_b7d7f,
    __Cr_source_location___impl_value_ea66f,
};
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_FlagValue_bool_ref_bool;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_1dd7;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithIsolateMixin, WithIsolateScopeMixin};
use crate::test_::unittests::wasm::wasm_runner::WithWasmTrapHandlerMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_8af0, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform {
    pub base: Platform,
    pub default_platform_: *mut Platform,
    pub no_memory_reducer_: FlagScope<bool>,
    pub task_runner_: shared_ptr<MockPlatform_MockTaskRunner>,
    pub job_handles_: __Cr_unordered_set_MockJobHandle_ptr_7b2e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform_vtable {
    pub destroy: unsafe fn(*mut MockPlatform),
    pub delete: unsafe fn(*mut MockPlatform),
    pub GetPageAllocator: unsafe fn(*mut MockPlatform) -> *mut PageAllocator,
    pub GetThreadIsolatedAllocator: unsafe fn(*mut MockPlatform) -> *mut ThreadIsolatedAllocator,
    pub GetZeroSegmentSize: unsafe fn(*mut MockPlatform) -> usize,
    pub OnCriticalMemoryPressure: unsafe fn(*mut MockPlatform),
    pub NumberOfWorkerThreads: unsafe fn(*mut MockPlatform) -> i32,
    pub GetForegroundTaskRunner: unsafe fn(*mut MockPlatform, *mut Isolate, TaskPriority) -> shared_ptr<TaskRunner>,
    pub IdleTasksEnabled: unsafe fn(*mut MockPlatform, *mut Isolate) -> bool,
    pub CreateBoostablePriorityScope: unsafe fn(*mut MockPlatform) -> unique_ptr_ScopedBoostablePriority,
    pub CreateBlockingScope: unsafe fn(*mut MockPlatform, BlockingType) -> unique_ptr_ScopedBlockingCall,
    pub MonotonicallyIncreasingTime: unsafe fn(*mut MockPlatform) -> f64,
    pub CurrentClockTimeMilliseconds: unsafe fn(*mut MockPlatform) -> isize,
    pub CurrentClockTimeMillis: unsafe fn(*mut MockPlatform) -> f64,
    pub CurrentClockTimeMillisecondsHighResolution: unsafe fn(*mut MockPlatform) -> f64,
    pub GetStackTracePrinter: unsafe fn(*mut MockPlatform) -> Option<unsafe fn()>,
    pub GetTracingController: unsafe fn(*mut MockPlatform) -> *mut TracingController,
    pub DumpWithoutCrashing: unsafe fn(*mut MockPlatform),
    pub GetHighAllocationThroughputObserver: unsafe fn(*mut MockPlatform) -> *mut HighAllocationThroughputObserver,
    pub CreateJobImpl: unsafe fn(*mut MockPlatform, TaskPriority, usize, *const SourceLocation) -> unique_ptr_JobHandle,
    pub PostTaskOnWorkerThreadImpl: unsafe fn(*mut MockPlatform, TaskPriority, usize, *const SourceLocation),
    pub PostDelayedTaskOnWorkerThreadImpl:
        unsafe fn(*mut MockPlatform, TaskPriority, usize, f64, *const SourceLocation),
}

pub static MockPlatform_VTABLE: rt::Const<(rt::VTable<MockPlatform_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockPlatform_vtable {
        destroy: MockPlatform::dtor,
        delete: |p0| unsafe {
            MockPlatform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetPageAllocator: MockPlatform::GetPageAllocator,
        GetThreadIsolatedAllocator: MockPlatform::GetThreadIsolatedAllocator,
        GetZeroSegmentSize: |p0| unsafe { Platform::GetZeroSegmentSize(p0 as *mut Platform) },
        OnCriticalMemoryPressure: MockPlatform::OnCriticalMemoryPressure,
        NumberOfWorkerThreads: MockPlatform::NumberOfWorkerThreads,
        GetForegroundTaskRunner: MockPlatform::GetForegroundTaskRunner,
        IdleTasksEnabled: MockPlatform::IdleTasksEnabled,
        CreateBoostablePriorityScope: |p0| unsafe { Platform::CreateBoostablePriorityScope(p0 as *mut Platform) },
        CreateBlockingScope: |p0, p1| unsafe { Platform::CreateBlockingScope(p0 as *mut Platform, p1) },
        MonotonicallyIncreasingTime: MockPlatform::MonotonicallyIncreasingTime,
        CurrentClockTimeMilliseconds: |p0| unsafe { Platform::CurrentClockTimeMilliseconds(p0 as *mut Platform) },
        CurrentClockTimeMillis: MockPlatform::CurrentClockTimeMillis,
        CurrentClockTimeMillisecondsHighResolution: |p0| unsafe {
            Platform::CurrentClockTimeMillisecondsHighResolution(p0 as *mut Platform)
        },
        GetStackTracePrinter: |p0| unsafe { Platform::GetStackTracePrinter(p0 as *mut Platform) },
        GetTracingController: MockPlatform::GetTracingController,
        DumpWithoutCrashing: |p0| unsafe { Platform::DumpWithoutCrashing(p0 as *mut Platform) },
        GetHighAllocationThroughputObserver: |p0| unsafe {
            Platform::GetHighAllocationThroughputObserver(p0 as *mut Platform)
        },
        CreateJobImpl: |p0, p1, p2, p3| unsafe { MockPlatform::CreateJobImpl(p0, p1, rt::same_bytes(p2), p3) },
        PostTaskOnWorkerThreadImpl: |p0, p1, p2, p3| unsafe {
            MockPlatform::PostTaskOnWorkerThreadImpl(p0, p1, rt::same_bytes(p2), p3)
        },
        PostDelayedTaskOnWorkerThreadImpl: |p0, p1, p2, p3, p4| unsafe {
            MockPlatform::PostDelayedTaskOnWorkerThreadImpl(p0, p1, rt::same_bytes(p2), p3, p4)
        },
    },
},));

impl MockPlatform {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, default_platform: *mut Platform) {
        *(this as *mut Platform) = Platform::new();
        (*this).base.vptr = &raw const MockPlatform_VTABLE.0.0.slots as *const rt::Table;
        (*this).default_platform_ = default_platform;
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            &raw mut (*this).no_memory_reducer_,
            &raw mut (*v8_flags.p()).memory_reducer,
            false,
        );
        (*this).task_runner_ = __Cr_make_shared_MockTaskRunner_0_684_9262b();
        (*this).job_handles_ = __Cr_unordered_set_MockJobHandle_ptr_7b2e9::new();
        rt::check!(!(*this).default_platform_.is_null(), V8_Fatal, c"(default_platform_) != nullptr");
        V8::SetPlatformForTesting(this as *mut Platform);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let mut begin_1 = __Cr_unordered_set_MockJobHandle_ptr_7b2e9::__Cr_begin_aca29(&raw mut (*this).job_handles_);
        let end_1 = __Cr_unordered_set_MockJobHandle_ptr_7b2e9::__Cr_end_58833(&raw mut (*this).job_handles_);
        while __Cr_op_ne_T_T_abc4b::<*mut MockPlatform_MockJobHandle, *mut MockPlatform_MockJobHandle>(begin_1, end_1) {
            let job_handle = *begin_1.op_deref();
            MockPlatform_MockJobHandle::ResetPlatform(job_handle);
            __hash_const_iterator_348c::op_inc(&raw mut begin_1);
        }
        if V8::GetCurrentPlatform() == this as *mut Platform {
            V8::SetPlatformForTesting((*this).default_platform_);
        }
        __Cr_unordered_set_MockJobHandle_ptr_7b2e9::__Cr_dtor_eee2f(&raw mut (*this).job_handles_);
        <shared_ptr<MockPlatform_MockTaskRunner>>::dtor(&raw mut (*this).task_runner_);
        FlagScope::<bool>::internal_dtor_04877(&raw mut (*this).no_memory_reducer_);
        Platform::dtor(this as *mut Platform);
    }

    #[inline]
    pub unsafe fn GetPageAllocator(this: *mut Self) -> *mut PageAllocator {
        ((**((*this).default_platform_ as *const *const Platform_vtable)).GetPageAllocator)((*this).default_platform_)
    }

    #[inline]
    pub unsafe fn OnCriticalMemoryPressure(this: *mut Self) {
        ((**((*this).default_platform_ as *const *const Platform_vtable)).OnCriticalMemoryPressure)(
            (*this).default_platform_,
        );
    }

    #[inline]
    pub unsafe fn NumberOfWorkerThreads(this: *mut Self) -> i32 {
        ((**((*this).default_platform_ as *const *const Platform_vtable)).NumberOfWorkerThreads)(
            (*this).default_platform_,
        )
    }

    #[inline]
    pub unsafe fn CreateJobImpl(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: __Cr_unique_ptr_JobTask_1a2db,
        location: *const SourceLocation,
    ) -> unique_ptr_JobHandle {
        let _job_task = rt::guard(&raw mut job_task);
        let mut orig_job_handle = NewDefaultJobHandle(
            this as *mut Platform,
            priority,
            __Cr_unique_ptr_JobTask_1a2db::new(&raw mut job_task),
            1,
        );
        let _orig_job_handle = rt::guard(&raw mut orig_job_handle);
        let mut job_handle = make_unique_MockJobHandle_9a0c(&raw mut orig_job_handle, &mut { this });
        let _job_handle = rt::guard(&raw mut job_handle);
        __Cr_unordered_set_MockJobHandle_ptr_7b2e9::__Cr_insert_T_f7975(
            &raw mut (*this).job_handles_,
            &mut job_handle.get(),
        );
        unique_ptr_JobHandle::__Cr_new_T_192_5224d::<MockPlatform_MockJobHandle>(&raw mut job_handle)
    }

    #[inline]
    pub unsafe fn GetForegroundTaskRunner(
        this: *mut Self,
        isolate: *mut Isolate,
        p2: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        <shared_ptr<TaskRunner>>::__Cr_new_T_407_d4e4d::<MockPlatform_MockTaskRunner>((*this).task_runner_)
    }

    #[inline]
    pub unsafe fn PostTaskOnWorkerThreadImpl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: __Cr_unique_ptr_Task_abff1,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::PostTask(
            (*this).task_runner_.op_arrow() as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9d921.p() }),
        );
    }

    #[inline]
    pub unsafe fn PostDelayedTaskOnWorkerThreadImpl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        Platform::PostDelayedTaskOnWorkerThread(
            (*this).default_platform_,
            priority,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            delay_in_seconds,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b7d7f.p() }),
        );
    }

    #[inline]
    pub unsafe fn MonotonicallyIncreasingTime(this: *mut Self) -> f64 {
        ((**((*this).default_platform_ as *const *const Platform_vtable)).MonotonicallyIncreasingTime)(
            (*this).default_platform_,
        )
    }

    #[inline]
    pub unsafe fn CurrentClockTimeMillis(this: *mut Self) -> f64 {
        ((**((*this).default_platform_ as *const *const Platform_vtable)).CurrentClockTimeMillis)(
            (*this).default_platform_,
        )
    }

    #[inline]
    pub unsafe fn IdleTasksEnabled(this: *mut Self, isolate: *mut Isolate) -> bool { false }

    #[inline]
    pub unsafe fn GetTracingController(this: *mut Self) -> *mut TracingController {
        ((**((*this).default_platform_ as *const *const Platform_vtable)).GetTracingController)(
            (*this).default_platform_,
        )
    }

    #[inline]
    pub unsafe fn GetThreadIsolatedAllocator(this: *mut Self) -> *mut ThreadIsolatedAllocator {
        ((**((*this).default_platform_ as *const *const Platform_vtable)).GetThreadIsolatedAllocator)(
            (*this).default_platform_,
        )
    }

    #[inline]
    pub unsafe fn ExecuteTasks(this: *mut Self) {
        MockPlatform_MockTaskRunner::ExecuteTasks((*this).task_runner_.op_arrow());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform_MockTaskRunner_vtable {
    pub IdleTasksEnabled: unsafe fn(*mut MockPlatform_MockTaskRunner) -> bool,
    pub NonNestableTasksEnabled: unsafe fn(*const MockPlatform_MockTaskRunner) -> bool,
    pub NonNestableDelayedTasksEnabled: unsafe fn(*const MockPlatform_MockTaskRunner) -> bool,
    pub destroy: unsafe fn(*mut MockPlatform_MockTaskRunner),
    pub delete: unsafe fn(*mut MockPlatform_MockTaskRunner),
    pub PostTaskImpl: unsafe fn(*mut MockPlatform_MockTaskRunner, usize, *const SourceLocation),
    pub PostNonNestableTaskImpl: unsafe fn(*mut MockPlatform_MockTaskRunner, usize, *const SourceLocation),
    pub PostDelayedTaskImpl: unsafe fn(*mut MockPlatform_MockTaskRunner, usize, f64, *const SourceLocation),
    pub PostNonNestableDelayedTaskImpl: unsafe fn(*mut MockPlatform_MockTaskRunner, usize, f64, *const SourceLocation),
    pub PostIdleTaskImpl: unsafe fn(*mut MockPlatform_MockTaskRunner, usize, *const SourceLocation),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform_MockTaskRunner {
    pub base: TaskRunner,
    pub tasks_lock_: Mutex,
    /// We do not execute tasks concurrently, so we only need one list of tasks.
    pub tasks_: queue_unique_ptr_Task,
}

pub static MockPlatform_MockTaskRunner_VTABLE: rt::Const<(rt::VTable<MockPlatform_MockTaskRunner_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockPlatform_MockTaskRunner_vtable {
            IdleTasksEnabled: MockPlatform_MockTaskRunner::IdleTasksEnabled,
            NonNestableTasksEnabled: MockPlatform_MockTaskRunner::NonNestableTasksEnabled,
            NonNestableDelayedTasksEnabled: MockPlatform_MockTaskRunner::NonNestableDelayedTasksEnabled,
            destroy: MockPlatform_MockTaskRunner::dtor,
            delete: |p0| unsafe {
                MockPlatform_MockTaskRunner::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PostTaskImpl: |p0, p1, p2| unsafe { MockPlatform_MockTaskRunner::PostTaskImpl(p0, rt::same_bytes(p1), p2) },
            PostNonNestableTaskImpl: |p0, p1, p2| unsafe {
                MockPlatform_MockTaskRunner::PostNonNestableTaskImpl(p0, rt::same_bytes(p1), p2)
            },
            PostDelayedTaskImpl: |p0, p1, p2, p3| unsafe {
                MockPlatform_MockTaskRunner::PostDelayedTaskImpl(p0, rt::same_bytes(p1), p2, p3)
            },
            PostNonNestableDelayedTaskImpl: |p0, p1, p2, p3| unsafe {
                MockPlatform_MockTaskRunner::PostNonNestableDelayedTaskImpl(p0, rt::same_bytes(p1), p2, p3)
            },
            PostIdleTaskImpl: |p0, p1, p2| unsafe {
                MockPlatform_MockTaskRunner::PostIdleTaskImpl(p0, rt::same_bytes(p1), p2)
            },
        },
    },));

impl MockPlatform_MockTaskRunner {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut TaskRunner) = TaskRunner::new();
        (*this).base.vptr = &raw const MockPlatform_MockTaskRunner_VTABLE.0.0.slots as *const rt::Table;
        Mutex::ctor(&raw mut (*this).tasks_lock_);
        (*this).tasks_ = queue_unique_ptr_Task::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        queue_unique_ptr_Task::__Cr_dtor_85011(&raw mut (*this).tasks_);
        Mutex::dtor(&raw mut (*this).tasks_lock_);
        TaskRunner::dtor(this as *mut TaskRunner);
    }

    #[inline]
    pub unsafe fn PostTaskImpl(this: *mut Self, mut task: __Cr_unique_ptr_Task_abff1, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        let _lock_scope = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).tasks_lock_));
        queue_unique_ptr_Task::__Cr_push_T_ea41d(&raw mut (*this).tasks_, &raw mut task);
    }

    #[inline]
    pub unsafe fn PostNonNestableTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::PostTask(
            this as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_48877.p() }),
        );
    }

    #[inline]
    pub unsafe fn PostDelayedTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::PostTask(
            this as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_aec96.p() }),
        );
    }

    #[inline]
    pub unsafe fn PostNonNestableDelayedTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::PostTask(
            this as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ea66f.p() }),
        );
    }

    #[inline]
    pub unsafe fn PostIdleTaskImpl(this: *mut Self, mut task: unique_ptr_IdleTask, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn IdleTasksEnabled(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn NonNestableTasksEnabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn NonNestableDelayedTasksEnabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn ExecuteTasks(this: *mut Self) {
        let mut tasks = queue_unique_ptr_Task::new();
        let _tasks = rt::guard(&raw mut tasks);
        loop {
            {
                let _lock_scope = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).tasks_lock_));
                queue_unique_ptr_Task::swap(&raw mut tasks, &raw mut (*this).tasks_);
            }
            if queue_unique_ptr_Task::__Cr_empty_const_db18b(&raw const tasks) {
                break;
            }
            while !queue_unique_ptr_Task::__Cr_empty_const_db18b(&raw const tasks) {
                let mut task =
                    __Cr_unique_ptr_Task_abff1::new(queue_unique_ptr_Task::__Cr_front_b235f::<64>(&raw mut tasks));
                let _task = rt::guard(&raw mut task);
                queue_unique_ptr_Task::__Cr_pop_27120(&raw mut tasks);
                let this_1 = task.op_arrow();
                ((**(this_1 as *const *const Task_vtable)).Run)(this_1);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform_MockJobHandle {
    pub base: JobHandle,
    pub orig_handle_: unique_ptr_JobHandle,
    pub platform_: *mut MockPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform_MockJobHandle_vtable {
    pub destroy: unsafe fn(*mut MockPlatform_MockJobHandle),
    pub delete: unsafe fn(*mut MockPlatform_MockJobHandle),
    pub NotifyConcurrencyIncrease: unsafe fn(*mut MockPlatform_MockJobHandle),
    pub Join: unsafe fn(*mut MockPlatform_MockJobHandle),
    pub Cancel: unsafe fn(*mut MockPlatform_MockJobHandle),
    pub CancelAndDetach: unsafe fn(*mut MockPlatform_MockJobHandle),
    pub IsActive: unsafe fn(*mut MockPlatform_MockJobHandle) -> bool,
    pub IsValid: unsafe fn(*mut MockPlatform_MockJobHandle) -> bool,
    pub UpdatePriorityEnabled: unsafe fn(*const MockPlatform_MockJobHandle) -> bool,
    pub UpdatePriority: unsafe fn(*mut MockPlatform_MockJobHandle, TaskPriority),
}

pub static MockPlatform_MockJobHandle_VTABLE: rt::Const<(rt::VTable<MockPlatform_MockJobHandle_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockPlatform_MockJobHandle_vtable {
            destroy: MockPlatform_MockJobHandle::dtor,
            delete: |p0| unsafe {
                MockPlatform_MockJobHandle::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            NotifyConcurrencyIncrease: MockPlatform_MockJobHandle::NotifyConcurrencyIncrease,
            Join: MockPlatform_MockJobHandle::Join,
            Cancel: MockPlatform_MockJobHandle::Cancel,
            CancelAndDetach: MockPlatform_MockJobHandle::CancelAndDetach,
            IsActive: MockPlatform_MockJobHandle::IsActive,
            IsValid: MockPlatform_MockJobHandle::IsValid,
            UpdatePriorityEnabled: |p0| unsafe { JobHandle::UpdatePriorityEnabled(p0 as *const JobHandle) },
            UpdatePriority: |p0, p1| unsafe { JobHandle::UpdatePriority(p0 as *mut JobHandle, p1) },
        },
    },));

impl MockPlatform_MockJobHandle {
    #[inline]
    pub unsafe fn new(mut orig_handle: unique_ptr_JobHandle, platform: *mut MockPlatform) -> Self {
        let _orig_handle = rt::guard(&raw mut orig_handle);
        let mut this = Self {
            base: JobHandle::new(),
            orig_handle_: unique_ptr_JobHandle::new(&raw mut orig_handle),
            platform_: platform,
        };
        this.base.vptr = &raw const MockPlatform_MockJobHandle_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockPlatform_MockJobHandle_VTABLE.0.0.slots as *const rt::Table;
        if !(*this).platform_.is_null() {
            __Cr_unordered_set_MockJobHandle_ptr_7b2e9::__Cr_erase_T_df66b(
                &raw mut (*(*this).platform_).job_handles_,
                &{ this },
            );
        }
        unique_ptr_JobHandle::__Cr_dtor_1a1d1(&raw mut (*this).orig_handle_);
        JobHandle::dtor(this as *mut JobHandle);
    }

    #[inline]
    pub unsafe fn ResetPlatform(this: *mut Self) { (*this).platform_ = std::ptr::null_mut::<MockPlatform>(); }

    #[inline]
    pub unsafe fn NotifyConcurrencyIncrease(this: *mut Self) {
        let this_1 = (*this).orig_handle_.op_arrow();
        ((**(this_1 as *const *const JobHandle_vtable)).NotifyConcurrencyIncrease)(this_1);
    }

    #[inline]
    pub unsafe fn Join(this: *mut Self) {
        let this_1 = (*this).orig_handle_.op_arrow();
        ((**(this_1 as *const *const JobHandle_vtable)).Join)(this_1);
    }

    #[inline]
    pub unsafe fn Cancel(this: *mut Self) {
        let this_1 = (*this).orig_handle_.op_arrow();
        ((**(this_1 as *const *const JobHandle_vtable)).Cancel)(this_1);
    }

    #[inline]
    pub unsafe fn CancelAndDetach(this: *mut Self) {
        let this_1 = (*this).orig_handle_.op_arrow();
        ((**(this_1 as *const *const JobHandle_vtable)).CancelAndDetach)(this_1);
    }

    #[inline]
    pub unsafe fn IsValid(this: *mut Self) -> bool {
        let this_1 = (*this).orig_handle_.op_arrow();
        ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1)
    }

    #[inline]
    pub unsafe fn IsActive(this: *mut Self) -> bool {
        let this_1 = (*this).orig_handle_.op_arrow();
        ((**(this_1 as *const *const JobHandle_vtable)).IsActive)(this_1)
    }
}

pub type CompilationStatus = i32;
pub mod compilation_status {
    pub const kPending: i32 = 0;
    pub const kFinished: i32 = 1;
    pub const kFailed: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstantiateResolver_vtable {
    pub OnInstantiationSucceeded: unsafe fn(*mut InstantiateResolver, usize),
    pub OnInstantiationFailed: unsafe fn(*mut InstantiateResolver, usize),
    pub destroy: unsafe fn(*mut InstantiateResolver),
    pub delete: unsafe fn(*mut InstantiateResolver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstantiateResolver {
    pub base: InstantiationResultResolver,
    pub isolate_: *mut crate::src::execution::isolate::Isolate,
    pub status_: *mut CompilationStatus,
    pub error_message_: *mut basic_string<i8>,
}

pub static InstantiateResolver_VTABLE: rt::Const<(rt::VTable<InstantiateResolver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InstantiateResolver_vtable {
            OnInstantiationSucceeded: |p0, p1| unsafe {
                InstantiateResolver::OnInstantiationSucceeded(p0, rt::same_bytes(p1))
            },
            OnInstantiationFailed: |p0, p1| unsafe {
                InstantiateResolver::OnInstantiationFailed(p0, rt::same_bytes(p1))
            },
            destroy: InstantiateResolver::dtor,
            delete: |p0| unsafe {
                InstantiateResolver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl InstantiateResolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstantiationResultResolver::dtor(this as *mut InstantiationResultResolver); }

    #[inline]
    pub unsafe fn new(
        isolate: *mut crate::src::execution::isolate::Isolate,
        status: *mut CompilationStatus,
        error_message: *mut basic_string<i8>,
    ) -> Self {
        let mut this = Self {
            base: InstantiationResultResolver::new(),
            isolate_: isolate,
            status_: status,
            error_message_: error_message,
        };
        this.base.vptr = &raw const InstantiateResolver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn OnInstantiationSucceeded(this: *mut Self, instance: DirectHandle<WasmInstanceObject>) {
        *(*this).status_ = compilation_status::kFinished;
    }

    #[inline]
    pub unsafe fn OnInstantiationFailed(this: *mut Self, error_reason: DirectHandle<JSAny>) {
        *(*this).status_ = compilation_status::kFailed;
        let str_ = Object::ToString_JSAny_DirectHandle((*this).isolate_, error_reason).ToHandleChecked();
        <basic_string<i8>>::assign(
            (*this).error_message_,
            rt::scoped(String_::ToCString(
                str_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                std::ptr::null_mut::<usize>(),
            ))
            .0
            .get(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileResolver_vtable {
    pub OnCompilationSucceeded: unsafe fn(*mut CompileResolver, usize),
    pub OnCompilationFailed: unsafe fn(*mut CompileResolver, usize),
    pub destroy: unsafe fn(*mut CompileResolver),
    pub delete: unsafe fn(*mut CompileResolver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileResolver {
    pub base: CompilationResultResolver,
    pub status_: *mut CompilationStatus,
    pub error_message_: *mut basic_string<i8>,
    pub isolate_: *mut crate::src::execution::isolate::Isolate,
    pub native_module_: *mut CppGCManaged_Ptr<NativeModule>,
}

pub static CompileResolver_VTABLE: rt::Const<(rt::VTable<CompileResolver_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileResolver_vtable {
        OnCompilationSucceeded: |p0, p1| unsafe { CompileResolver::OnCompilationSucceeded(p0, rt::same_bytes(p1)) },
        OnCompilationFailed: |p0, p1| unsafe { CompileResolver::OnCompilationFailed(p0, rt::same_bytes(p1)) },
        destroy: CompileResolver::dtor,
        delete: |p0| unsafe {
            CompileResolver::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl CompileResolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompilationResultResolver::dtor(this as *mut CompilationResultResolver); }

    #[inline]
    pub unsafe fn new(
        status: *mut CompilationStatus,
        error_message: *mut basic_string<i8>,
        isolate: *mut crate::src::execution::isolate::Isolate,
        native_module: *mut CppGCManaged_Ptr<NativeModule>,
    ) -> Self {
        let mut this = Self {
            base: CompilationResultResolver::new(),
            status_: status,
            error_message_: error_message,
            isolate_: isolate,
            native_module_: native_module,
        };
        this.base.vptr = &raw const CompileResolver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn OnCompilationSucceeded(this: *mut Self, module: DirectHandle<WasmModuleObject>) {
        if !module.is_null() {
            CppGCManaged_Ptr::<NativeModule>::op_assign(
                (*this).native_module_,
                &mut rt::scoped(WasmModuleObject::native_module(
                    module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            );
            WasmEngine::AsyncInstantiate(
                GetWasmEngine(),
                (*this).isolate_,
                unique_ptr_InstantiationResultResolver::__Cr_new_T_192_5224d::<InstantiateResolver>(
                    &mut rt::scoped(make_unique_T_712::<InstantiateResolver>(InstantiateResolver::new(
                        (*this).isolate_,
                        (*this).status_,
                        (*this).error_message_,
                    )))
                    .0,
                ),
                module,
                MaybeDirectHandle::<JSReceiver>::new(),
            );
        }
    }

    #[inline]
    pub unsafe fn OnCompilationFailed(this: *mut Self, error_reason: DirectHandle<JSAny>) {
        *(*this).status_ = compilation_status::kFailed;
        let str_ = Object::ToString_JSAny_DirectHandle((*this).isolate_, error_reason).ToHandleChecked();
        <basic_string<i8>>::assign(
            (*this).error_message_,
            rt::scoped(String_::ToCString(
                str_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                std::ptr::null_mut::<usize>(),
            ))
            .0
            .get(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithMockPlatformMixin_WasmUninitializedTestBase {
    pub base: WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>,
    pub mock_platform_: MockPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithMockPlatformMixin_WasmUninitializedTestBase_vtable {
    pub destroy: unsafe fn(*mut WithMockPlatformMixin_WasmUninitializedTestBase),
    pub delete: unsafe fn(*mut WithMockPlatformMixin_WasmUninitializedTestBase),
    pub SetUp: unsafe fn(*mut WithMockPlatformMixin_WasmUninitializedTestBase),
    pub TearDown: unsafe fn(*mut WithMockPlatformMixin_WasmUninitializedTestBase),
    pub TestBody: unsafe fn(*mut WithMockPlatformMixin_WasmUninitializedTestBase),
    pub Setup:
        unsafe fn(*mut WithMockPlatformMixin_WasmUninitializedTestBase) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithMockPlatformMixin_WasmUninitializedTestBase_VTABLE: rt::Const<(
    rt::VTable<WithMockPlatformMixin_WasmUninitializedTestBase_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithMockPlatformMixin_WasmUninitializedTestBase_vtable {
        destroy: WithMockPlatformMixin_WasmUninitializedTestBase::dtor,
        delete: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: WithMockPlatformMixin_WasmUninitializedTestBase::TearDown,
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithMockPlatformMixin_WasmUninitializedTestBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WithMockPlatformMixin_WasmUninitializedTestBase_VTABLE.0.0.slots as *const rt::Table;
        MockPlatform::dtor(&raw mut (*this).mock_platform_);
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixin<Test>>::wasm_dtor_6a151(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixin<Test>>::wasm_ctor_2f5f6(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WithMockPlatformMixin_WasmUninitializedTestBase_VTABLE.0.0.slots as *const rt::Table;
        MockPlatform::ctor(
            &raw mut (*this).mock_platform_,
            WithDefaultPlatformMixin::<Test>::platform(this as *const WithDefaultPlatformMixin<Test>),
        );
    }

    #[inline]
    pub unsafe fn TearDown(this: *mut Self) {
        // Restore default_platform_ before ~IsolateWrapper() calls
        // v8::platform::PumpMessageLoop.
        if V8::GetCurrentPlatform() == &raw mut (*this).mock_platform_ as *mut Platform {
            V8::SetPlatformForTesting(WithDefaultPlatformMixin::<Test>::platform(
                this as *const WithDefaultPlatformMixin<Test>,
            ));
        }
        Test::TearDown(this as *mut Test);
    }

    #[inline]
    pub unsafe fn mock_platform(this: *mut Self) -> *mut MockPlatform { &raw mut (*this).mock_platform_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricsRecorder {
    pub base: Recorder,
    pub module_decoded_: vector_WasmModuleDecoded,
    pub module_compiled_: vector_WasmModuleCompiled,
    pub module_instantiated_: vector_WasmModuleInstantiated,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricsRecorder_vtable {
    pub destroy: unsafe fn(*mut MetricsRecorder),
    pub delete: unsafe fn(*mut MetricsRecorder),
    pub AddMainThreadEvent: unsafe fn(*mut MetricsRecorder, *const GarbageCollectionFullCycle, usize),
    pub AddMainThreadEvent_2:
        unsafe fn(*mut MetricsRecorder, *const GarbageCollectionFullMainThreadIncrementalMark, usize),
    pub AddMainThreadEvent_3: unsafe fn(
        *mut MetricsRecorder,
        *const GarbageCollectionBatchedEvents<GarbageCollectionFullMainThreadIncrementalMark>,
        usize,
    ),
    pub AddMainThreadEvent_4:
        unsafe fn(*mut MetricsRecorder, *const GarbageCollectionFullMainThreadIncrementalSweep, usize),
    pub AddMainThreadEvent_5: unsafe fn(
        *mut MetricsRecorder,
        *const GarbageCollectionBatchedEvents<GarbageCollectionFullMainThreadIncrementalSweep>,
        usize,
    ),
    pub AddMainThreadEvent_6: unsafe fn(*mut MetricsRecorder, *const GarbageCollectionYoungCycle, usize),
    pub AddMainThreadEvent_7: unsafe fn(*mut MetricsRecorder, *const WasmModuleDecoded, usize),
    pub AddMainThreadEvent_8: unsafe fn(*mut MetricsRecorder, *const WasmModuleCompiled, usize),
    pub AddMainThreadEvent_9: unsafe fn(*mut MetricsRecorder, *const WasmModuleInstantiated, usize),
    pub AddThreadSafeEvent: unsafe fn(*mut MetricsRecorder, *const WasmModulesPerIsolate),
    pub NotifyIsolateDisposal: unsafe fn(*mut MetricsRecorder),
}

pub static MetricsRecorder_VTABLE: rt::Const<(rt::VTable<MetricsRecorder_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MetricsRecorder_vtable {
        destroy: MetricsRecorder::dtor,
        delete: |p0| unsafe {
            MetricsRecorder::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        AddMainThreadEvent: |p0, p1, p2| unsafe {
            Recorder::AddMainThreadEvent_GarbageCollectionFullCycle_ref(p0 as *mut Recorder, p1, rt::same_bytes(p2))
        },
        AddMainThreadEvent_2: |p0, p1, p2| unsafe {
            Recorder::AddMainThreadEvent_GarbageCollectionFullMainThreadIncrementalMark_ref(
                p0 as *mut Recorder,
                p1,
                rt::same_bytes(p2),
            )
        },
        AddMainThreadEvent_3: |p0, p1, p2| unsafe {
            Recorder::AddMainThreadEvent_GarbageCollectionFullMainThreadBatchedIncrementalMark_ref(
                p0 as *mut Recorder,
                p1,
                rt::same_bytes(p2),
            )
        },
        AddMainThreadEvent_4: |p0, p1, p2| unsafe {
            Recorder::AddMainThreadEvent_GarbageCollectionFullMainThreadIncrementalSweep_ref(
                p0 as *mut Recorder,
                p1,
                rt::same_bytes(p2),
            )
        },
        AddMainThreadEvent_5: |p0, p1, p2| unsafe {
            Recorder::AddMainThreadEvent_GarbageCollectionFullMainThreadBatchedIncrementalSweep_ref(
                p0 as *mut Recorder,
                p1,
                rt::same_bytes(p2),
            )
        },
        AddMainThreadEvent_6: |p0, p1, p2| unsafe {
            Recorder::AddMainThreadEvent_GarbageCollectionYoungCycle_ref(p0 as *mut Recorder, p1, rt::same_bytes(p2))
        },
        AddMainThreadEvent_7: |p0, p1, p2| unsafe { MetricsRecorder::AddMainThreadEvent(p0, p1, rt::same_bytes(p2)) },
        AddMainThreadEvent_8: |p0, p1, p2| unsafe {
            MetricsRecorder::AddMainThreadEvent_WasmModuleCompiled_ref(p0, p1, rt::same_bytes(p2))
        },
        AddMainThreadEvent_9: |p0, p1, p2| unsafe {
            MetricsRecorder::AddMainThreadEvent_WasmModuleInstantiated_ref(p0, p1, rt::same_bytes(p2))
        },
        AddThreadSafeEvent: |p0, p1| unsafe { Recorder::AddThreadSafeEvent(p0 as *mut Recorder, p1) },
        NotifyIsolateDisposal: |p0| unsafe { Recorder::NotifyIsolateDisposal(p0 as *mut Recorder) },
    },
},));

impl MetricsRecorder {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: Recorder::new(),
            module_decoded_: vector_WasmModuleDecoded::new(),
            module_compiled_: vector_WasmModuleCompiled::new(),
            module_instantiated_: vector_WasmModuleInstantiated::new(),
        };
        this.base.vptr = &raw const MetricsRecorder_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MetricsRecorder_VTABLE.0.0.slots as *const rt::Table;
        vector_WasmModuleInstantiated::__Cr_dtor_6810b(&raw mut (*this).module_instantiated_);
        vector_WasmModuleCompiled::__Cr_dtor_6810b(&raw mut (*this).module_compiled_);
        vector_WasmModuleDecoded::__Cr_dtor_6810b(&raw mut (*this).module_decoded_);
        Recorder::dtor(this as *mut Recorder);
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent(this: *mut Self, event: *const WasmModuleDecoded, id: Recorder_ContextId) {
        rt::check!(!id.IsEmpty(), V8_Fatal, c"!id.IsEmpty()");
        vector_WasmModuleDecoded::__Cr_emplace_back_T_1091_22289(&raw mut (*this).module_decoded_, event);
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent_WasmModuleCompiled_ref(
        this: *mut Self,
        event: *const WasmModuleCompiled,
        id: Recorder_ContextId,
    ) {
        rt::check!(!id.IsEmpty(), V8_Fatal, c"!id.IsEmpty()");
        vector_WasmModuleCompiled::__Cr_emplace_back_T_1091_22289(&raw mut (*this).module_compiled_, event);
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent_WasmModuleInstantiated_ref(
        this: *mut Self,
        event: *const WasmModuleInstantiated,
        id: Recorder_ContextId,
    ) {
        rt::check!(!id.IsEmpty(), V8_Fatal, c"!id.IsEmpty()");
        vector_WasmModuleInstantiated::__Cr_emplace_back_T_1091_22289(&raw mut (*this).module_instantiated_, event);
    }
}

pub unsafe fn RunCompile_TestEventMetrics(
    platform: *mut MockPlatform,
    isolate: *mut crate::src::execution::isolate::Isolate,
) {
    if (*v8_flags.p()).memory_balancer.to_bool() {
        return;
    }
    rt::local!(no_wasm_dynamic_tiering, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        no_wasm_dynamic_tiering,
        &raw mut (*v8_flags.p()).wasm_dynamic_tiering,
        false,
    );
    let _no_wasm_dynamic_tiering = rt::guard(no_wasm_dynamic_tiering);
    let mut recorder = make_shared_MetricsRecorder_0();
    let _recorder = rt::guard(&raw mut recorder);
    Isolate::SetMetricsRecorder(
        isolate as *mut Isolate,
        &rt::scoped(<shared_ptr<Recorder>>::__Cr_new_T_407_d4e4d::<MetricsRecorder>(recorder)).0,
    );
    ThreadTicks::IsSupported();
    let sigs = rt::room!(TestSignatures);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"RunCompile_TestEventMetrics".as_ptr());
    let _zone = rt::guard(zone);
    let builder = Zone::New_WasmModuleBuilder(zone, zone);
    let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_v());
    WasmModuleBuilder::AddExport(
        WasmFunctionBuilder::builder(f),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"main".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        f,
    );
    WasmFunctionBuilder::EmitCode(
        f,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((0i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 4] as *const u8,
            __size_: 4,
        },
    );
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
    WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
    let enabled_features = WasmEnabledFeatures::FromIsolate(isolate);
    let mut status = compilation_status::kPending;
    rt::local!(error_message, basic_string<i8>);
    <basic_string<i8>>::ctor(error_message);
    let _error_message = rt::guard(error_message);
    let mut native_module = CppGCManaged_Ptr::<NativeModule>::new();
    let _native_module = rt::guard(&raw mut native_module);
    rt::local!(bytes, UniqueArray<u8, *const u8>);
    {
        rt::temp!(t_1, UniqueArray<u8>);
        UniqueCopyOf_ZoneBuffer(t_1.p(), &raw const buffer);
        UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(bytes, t_1.live());
    }
    let _bytes = rt::guard(bytes);
    {
        rt::temp!(t_2, CompileTimeImports);
        rt::temp!(t_4, shared_ptr<CompileResolver>);
        rt::temp!(t_3, UniqueArray<u8, *const u8>);
        WasmEngine::AsyncCompile(
            GetWasmEngine(),
            isolate,
            enabled_features,
            {
                CompileTimeImports::ctor(t_2.p());
                t_2.live()
            },
            <shared_ptr<CompilationResultResolver>>::__Cr_new_T_418_2498b::<CompileResolver>({
                *t_4.p() =
                    make_shared_CompileResolver_d169(&raw mut status, error_message, isolate, &raw mut native_module);
                t_4.live()
            }),
            {
                UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(t_3.p(), bytes);
                t_3.live()
            },
            c"CompileAndInstantiateWasmModuleForTesting".as_ptr(),
        );
    }
    // Finish compilation tasks.
    while status == compilation_status::kPending {
        MockPlatform::ExecuteTasks(platform);
    }
    MockPlatform::ExecuteTasks(platform); // Complete pending tasks beyond compilation.
    let _cmp = base_CmpEQImpl_T_T_424_100d3(compilation_status::kFinished, status);
    rt::check!(_cmp, V8_Fatal, c"CompilationStatus::kFinished == status");
    let _cmp =
        CmpEQImpl_i32_usize(1, vector_WasmModuleDecoded::size(&raw const (*recorder.op_arrow()).module_decoded_));
    rt::check!(_cmp, V8_Fatal, c"1 == recorder->module_decoded_.size()");
    rt::check!(
        (*vector_WasmModuleDecoded::back(&raw mut (*recorder.op_arrow()).module_decoded_)).success,
        V8_Fatal,
        c"recorder->module_decoded_.back().success"
    );
    rt::check!(
        (*vector_WasmModuleDecoded::back(&raw mut (*recorder.op_arrow()).module_decoded_)).async_,
        V8_Fatal,
        c"recorder->module_decoded_.back().async"
    );
    let _cmp = CmpEQImpl_FlagValue_bool_ref_bool(
        (*v8_flags.p()).wasm_test_streaming,
        (*vector_WasmModuleDecoded::back(&raw mut (*recorder.op_arrow()).module_decoded_)).streamed,
    );
    rt::check!(_cmp, V8_Fatal, c"i::v8_flags.wasm_test_streaming == recorder->module_decoded_.back().streamed");
    let _cmp = CmpEQImpl_usize_usize(
        ZoneBuffer::size(&raw const buffer),
        (*vector_WasmModuleDecoded::back(&raw mut (*recorder.op_arrow()).module_decoded_)).module_size_in_bytes,
    );
    rt::check!(_cmp, V8_Fatal, c"buffer.size() == recorder->module_decoded_.back().module_size_in_bytes");
    let _cmp = CmpEQImpl_i32_usize(
        1,
        (*vector_WasmModuleDecoded::back(&raw mut (*recorder.op_arrow()).module_decoded_)).function_count,
    );
    rt::check!(_cmp, V8_Fatal, c"1 == recorder->module_decoded_.back().function_count");
    let _cmp = CmpLEImpl_i32_isize(
        0,
        (*vector_WasmModuleDecoded::back(&raw mut (*recorder.op_arrow()).module_decoded_)).wall_clock_duration_in_us,
    );
    rt::check!(_cmp, V8_Fatal, c"0 <= recorder->module_decoded_.back().wall_clock_duration_in_us");
    let _cmp =
        CmpEQImpl_i32_usize(1, vector_WasmModuleCompiled::size(&raw const (*recorder.op_arrow()).module_compiled_));
    rt::check!(_cmp, V8_Fatal, c"1 == recorder->module_compiled_.size()");
    rt::check!(
        (*vector_WasmModuleCompiled::back(&raw mut (*recorder.op_arrow()).module_compiled_)).success,
        V8_Fatal,
        c"recorder->module_compiled_.back().success"
    );
    rt::check!(
        (*vector_WasmModuleCompiled::back(&raw mut (*recorder.op_arrow()).module_compiled_)).async_,
        V8_Fatal,
        c"recorder->module_compiled_.back().async"
    );
    let _cmp = CmpEQImpl_FlagValue_bool_ref_bool(
        (*v8_flags.p()).wasm_test_streaming,
        (*vector_WasmModuleCompiled::back(&raw mut (*recorder.op_arrow()).module_compiled_)).streamed,
    );
    rt::check!(_cmp, V8_Fatal, c"i::v8_flags.wasm_test_streaming == recorder->module_compiled_.back().streamed");
    rt::check!(
        !(*vector_WasmModuleCompiled::back(&raw mut (*recorder.op_arrow()).module_compiled_)).cached,
        V8_Fatal,
        c"!recorder->module_compiled_.back().cached"
    );
    rt::check!(
        !(*vector_WasmModuleCompiled::back(&raw mut (*recorder.op_arrow()).module_compiled_)).deserialized,
        V8_Fatal,
        c"!recorder->module_compiled_.back().deserialized"
    );
    let _cmp = CmpEQImpl_FlagValue_bool_ref_bool(
        (*v8_flags.p()).wasm_lazy_compilation,
        (*vector_WasmModuleCompiled::back(&raw mut (*recorder.op_arrow()).module_compiled_)).lazy,
    );
    rt::check!(_cmp, V8_Fatal, c"v8_flags.wasm_lazy_compilation == recorder->module_compiled_.back().lazy");
    let _cmp = CmpLTImpl_i32_usize(
        0,
        (*vector_WasmModuleCompiled::back(&raw mut (*recorder.op_arrow()).module_compiled_)).code_size_in_bytes,
    );
    rt::check!(_cmp, V8_Fatal, c"0 < recorder->module_compiled_.back().code_size_in_bytes");
    let _cmp = CmpEQImpl_usize_usize(
        NativeModule::generated_code_size(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module)),
        (*vector_WasmModuleCompiled::back(&raw mut (*recorder.op_arrow()).module_compiled_)).code_size_in_bytes,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"native_module->generated_code_size() == recorder->module_compiled_.back().code_size_in_bytes"
    );
    let _cmp = CmpLEImpl_i32_isize(
        0,
        (*vector_WasmModuleCompiled::back(&raw mut (*recorder.op_arrow()).module_compiled_)).wall_clock_duration_in_us,
    );
    rt::check!(_cmp, V8_Fatal, c"0 <= recorder->module_compiled_.back().wall_clock_duration_in_us");
    let _cmp = CmpEQImpl_i32_usize(
        1,
        vector_WasmModuleInstantiated::size(&raw const (*recorder.op_arrow()).module_instantiated_),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == recorder->module_instantiated_.size()");
    rt::check!(
        (*vector_WasmModuleInstantiated::back(&raw mut (*recorder.op_arrow()).module_instantiated_)).success,
        V8_Fatal,
        c"recorder->module_instantiated_.back().success"
    );
    // We currently don't support true async instantiation.
    rt::check!(
        !(*vector_WasmModuleInstantiated::back(&raw mut (*recorder.op_arrow()).module_instantiated_)).async_,
        V8_Fatal,
        c"!recorder->module_instantiated_.back().async"
    );
    let _cmp = CmpEQImpl_i32_usize(
        0,
        (*vector_WasmModuleInstantiated::back(&raw mut (*recorder.op_arrow()).module_instantiated_))
            .imported_function_count,
    );
    rt::check!(_cmp, V8_Fatal, c"0 == recorder->module_instantiated_.back().imported_function_count");
    let _cmp = CmpLEImpl_i32_isize(
        0,
        (*vector_WasmModuleInstantiated::back(&raw mut (*recorder.op_arrow()).module_instantiated_))
            .wall_clock_duration_in_us,
    );
    rt::check!(_cmp, V8_Fatal, c"0 <= recorder->module_instantiated_.back().wall_clock_duration_in_us");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMetricsTest_AsyncTestEventMetrics_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMetricsTest_AsyncTestEventMetrics_Test_vtable {
    pub destroy: unsafe fn(*mut WasmMetricsTest_AsyncTestEventMetrics_Test),
    pub delete: unsafe fn(*mut WasmMetricsTest_AsyncTestEventMetrics_Test),
    pub SetUp: unsafe fn(*mut WasmMetricsTest_AsyncTestEventMetrics_Test),
    pub TearDown: unsafe fn(*mut WasmMetricsTest_AsyncTestEventMetrics_Test),
    pub TestBody: unsafe fn(*mut WasmMetricsTest_AsyncTestEventMetrics_Test),
    pub Setup: unsafe fn(*mut WasmMetricsTest_AsyncTestEventMetrics_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmMetricsTest_AsyncTestEventMetrics_Test_VTABLE: rt::Const<(
    rt::VTable<WasmMetricsTest_AsyncTestEventMetrics_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmMetricsTest_AsyncTestEventMetrics_Test_vtable {
        destroy: WasmMetricsTest_AsyncTestEventMetrics_Test::dtor,
        delete: |p0| unsafe {
            WasmMetricsTest_AsyncTestEventMetrics_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: WasmMetricsTest_AsyncTestEventMetrics_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmMetricsTest_AsyncTestEventMetrics_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        >::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        )));
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        RunCompile_TestEventMetrics(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_003ee(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WasmMetricsTest_AsyncTestEventMetrics_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmMetricsTest_AsyncTestEventMetrics_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmMetricsTest_AsyncTestEventMetrics_Test_test_info_() {
    *WasmMetricsTest_AsyncTestEventMetrics_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_25f2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmMetricsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestEventMetrics".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-metrics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    337,
                );
                t_2.live()
            },
            GetTypeId_1dd7(),
            SuiteApiResolver_8af0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-metrics-unittest.cc".as_ptr(),
                337,
            ),
            SuiteApiResolver_8af0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-metrics-unittest.cc".as_ptr(),
                337,
            ),
            unique_ptr_25f2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmMetricsTest_AsyncTestEventMetrics_Test>>(
                    TestFactoryImpl::<WasmMetricsTest_AsyncTestEventMetrics_Test>::internal_new_a890b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMetricsTest_AsyncTestEventMetrics_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_5165d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMetricsTest_StreamingTestEventMetrics_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMetricsTest_StreamingTestEventMetrics_Test_vtable {
    pub destroy: unsafe fn(*mut WasmMetricsTest_StreamingTestEventMetrics_Test),
    pub delete: unsafe fn(*mut WasmMetricsTest_StreamingTestEventMetrics_Test),
    pub SetUp: unsafe fn(*mut WasmMetricsTest_StreamingTestEventMetrics_Test),
    pub TearDown: unsafe fn(*mut WasmMetricsTest_StreamingTestEventMetrics_Test),
    pub TestBody: unsafe fn(*mut WasmMetricsTest_StreamingTestEventMetrics_Test),
    pub Setup:
        unsafe fn(*mut WasmMetricsTest_StreamingTestEventMetrics_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmMetricsTest_StreamingTestEventMetrics_Test_VTABLE: rt::Const<(
    rt::VTable<WasmMetricsTest_StreamingTestEventMetrics_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmMetricsTest_StreamingTestEventMetrics_Test_vtable {
        destroy: WasmMetricsTest_StreamingTestEventMetrics_Test::dtor,
        delete: |p0| unsafe {
            WasmMetricsTest_StreamingTestEventMetrics_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: WasmMetricsTest_StreamingTestEventMetrics_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmMetricsTest_StreamingTestEventMetrics_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(streaming_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(streaming_scope, &raw mut (*v8_flags.p()).wasm_test_streaming, true);
        let _streaming_scope = rt::guard(streaming_scope);
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        >::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        )));
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        RunCompile_TestEventMetrics(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_003ee(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WasmMetricsTest_StreamingTestEventMetrics_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmMetricsTest_StreamingTestEventMetrics_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmMetricsTest_StreamingTestEventMetrics_Test_test_info_() {
    *WasmMetricsTest_StreamingTestEventMetrics_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9fa1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmMetricsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StreamingTestEventMetrics".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-metrics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    337,
                );
                t_2.live()
            },
            GetTypeId_1dd7(),
            SuiteApiResolver_8af0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-metrics-unittest.cc".as_ptr(),
                337,
            ),
            SuiteApiResolver_8af0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-metrics-unittest.cc".as_ptr(),
                337,
            ),
            unique_ptr_9fa1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmMetricsTest_StreamingTestEventMetrics_Test>>(
                    TestFactoryImpl::<WasmMetricsTest_StreamingTestEventMetrics_Test>::internal_new_e3ad0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMetricsTest_StreamingTestEventMetrics_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_5165d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMetricsTest_SyncTestEventMetrics_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMetricsTest_SyncTestEventMetrics_Test_vtable {
    pub destroy: unsafe fn(*mut WasmMetricsTest_SyncTestEventMetrics_Test),
    pub delete: unsafe fn(*mut WasmMetricsTest_SyncTestEventMetrics_Test),
    pub SetUp: unsafe fn(*mut WasmMetricsTest_SyncTestEventMetrics_Test),
    pub TearDown: unsafe fn(*mut WasmMetricsTest_SyncTestEventMetrics_Test),
    pub TestBody: unsafe fn(*mut WasmMetricsTest_SyncTestEventMetrics_Test),
    pub Setup: unsafe fn(*mut WasmMetricsTest_SyncTestEventMetrics_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmMetricsTest_SyncTestEventMetrics_Test_VTABLE: rt::Const<(
    rt::VTable<WasmMetricsTest_SyncTestEventMetrics_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmMetricsTest_SyncTestEventMetrics_Test_vtable {
        destroy: WasmMetricsTest_SyncTestEventMetrics_Test::dtor,
        delete: |p0| unsafe {
            WasmMetricsTest_SyncTestEventMetrics_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: WasmMetricsTest_SyncTestEventMetrics_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmMetricsTest_SyncTestEventMetrics_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        >::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        )));
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        RunCompile_TestEventMetrics(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_003ee(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WasmMetricsTest_SyncTestEventMetrics_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmMetricsTest_SyncTestEventMetrics_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmMetricsTest_SyncTestEventMetrics_Test_test_info_() {
    *WasmMetricsTest_SyncTestEventMetrics_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_74d9);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmMetricsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SyncTestEventMetrics".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/wasm-metrics-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        337,
                    );
                    t_2.live()
                },
                GetTypeId_1dd7(),
                SuiteApiResolver_8af0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/wasm-metrics-unittest.cc".as_ptr(),
                    337,
                ),
                SuiteApiResolver_8af0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/wasm-metrics-unittest.cc".as_ptr(),
                    337,
                ),
                unique_ptr_74d9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmMetricsTest_SyncTestEventMetrics_Test>>(
                        TestFactoryImpl::<WasmMetricsTest_SyncTestEventMetrics_Test>::internal_new_a9643(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmMetricsTest_SyncTestEventMetrics_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_5165d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}
