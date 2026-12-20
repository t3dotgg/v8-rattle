// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/streaming-compilation-unittest.cc

use crate::imports::strcmp;
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_callbacks::{CrashKeySize, crash_key_size};
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_DisallowJavascriptExecutionScope, Isolate_Scope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, JobHandle, JobHandle_vtable, PageAllocator, Platform,
    Platform_vtable, TaskPriority, TaskRunner, Task_vtable, ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_profiler::{
    CpuProfile, CpuProfiler, CpuProfilingOptions, cpu_profile_source, kDebugNaming, kLazyLogging, kLeafNodeLineNumbers,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{
    WasmModuleCompilation, WasmModuleObject_CompileOptions, WasmModuleObject_CompileOptions_Builtins,
    WasmStreaming_ModuleCachingInterface,
};
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr_atomic_d82f7};
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4};
use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_fn_7a52a, __policy_storage};
use crate::lib::__hash_table::{__Cr_op_ne_T_T_abc4b, __hash_const_iterator_1e82};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_04e5_504e5, __Cr_unique_ptr_0924_70924, __Cr_unique_ptr_1006_f1006, __Cr_unique_ptr_2dc0_22dc0,
    __Cr_unique_ptr_2e0e_42e0e, __Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_c78c_2c78c,
    __Cr_unique_ptr_db8c_7db8c, __Cr_unique_ptr_f183_c6f87adb7d41f183, make_unique_T_712, make_unique_usize,
    unique_ptr_0151, unique_ptr_0176, unique_ptr_0242, unique_ptr_04dc, unique_ptr_05e3, unique_ptr_08ef,
    unique_ptr_0d99, unique_ptr_0e03, unique_ptr_1215, unique_ptr_1273, unique_ptr_18c3, unique_ptr_1a27,
    unique_ptr_1b52, unique_ptr_1c8c, unique_ptr_1dcc, unique_ptr_1ec9, unique_ptr_1fd2, unique_ptr_25ce,
    unique_ptr_29fc, unique_ptr_2c8a, unique_ptr_2cc8, unique_ptr_33ec, unique_ptr_351e, unique_ptr_369e,
    unique_ptr_38f8, unique_ptr_3c24, unique_ptr_3e05, unique_ptr_3ebc, unique_ptr_3f11, unique_ptr_41f0,
    unique_ptr_420d, unique_ptr_47f4, unique_ptr_4a4b, unique_ptr_4c9d, unique_ptr_5075, unique_ptr_52c0,
    unique_ptr_532d, unique_ptr_53fa, unique_ptr_5479, unique_ptr_5534, unique_ptr_5c1d, unique_ptr_5cc3,
    unique_ptr_5ce4, unique_ptr_6481, unique_ptr_6501, unique_ptr_67fb, unique_ptr_6b2a, unique_ptr_6d2c,
    unique_ptr_6e92, unique_ptr_6ea2, unique_ptr_7013, unique_ptr_7230, unique_ptr_72a6, unique_ptr_7572,
    unique_ptr_775f, unique_ptr_794f, unique_ptr_7d23, unique_ptr_8268, unique_ptr_85ad, unique_ptr_8742,
    unique_ptr_92aa, unique_ptr_9432, unique_ptr_9ac8, unique_ptr_9d5d, unique_ptr_9e7d, unique_ptr_Allocator,
    unique_ptr_DiscardedSamplesDelegate, unique_ptr_IdleTask, unique_ptr_JobHandle, unique_ptr_ScopedBlockingCall,
    unique_ptr_ScopedBoostablePriority, unique_ptr_WasmModuleCompilation, unique_ptr_a5a0, unique_ptr_a713,
    unique_ptr_ae81, unique_ptr_b217, unique_ptr_b50a, unique_ptr_b9bc, unique_ptr_baaf, unique_ptr_c656,
    unique_ptr_c8e1, unique_ptr_d44b, unique_ptr_d87b, unique_ptr_db97, unique_ptr_dccf, unique_ptr_dda8,
    unique_ptr_e033, unique_ptr_e5d1, unique_ptr_e7f3, unique_ptr_e822, unique_ptr_e9c6, unique_ptr_eed5,
    unique_ptr_eef1, unique_ptr_f43a, unique_ptr_fc20, unique_ptr_fc5d, unique_ptr_fc74,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{
    vector_Handle_WasmExportedFunction, vector_JsType, vector_WasmCode_ptr, vector_WasmFunction,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::{
    __Cr_op_ne_T_T_62e59, __list_const_iterator_ae61, __list_iterator_d5db, list_pair_unique_ptr_Task_TimeTicks,
};
use crate::lib::queue::queue_unique_ptr_Task;
use crate::lib::source_location::source_location;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::__Cr_unordered_set_MockJobHandle_ptr_0e0cc;
use crate::lib::variant::{__Cr_holds_alternative_T_1345_975eb, variant_5f3a};
use crate::src::base::logging::{
    CmpEQImpl_usize, CmpLEImpl_usize_usize, CmpLTImpl_usize_usize, CmpNEImpl_usize_usize, V8_Fatal,
    base_CmpEQImpl_T_T_424_100d3, base_CmpEQImpl_T_T_424_1ec8d, base_CmpEQImpl_T_T_424_52daf,
};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::vector::{base_VectorOf_T_256_c0fd9, base_Vector_d161b};
use crate::src::builtins::copies::src::base::logging::CmpLEImpl_i32_isize;
use crate::src::codegen::machine_type::MachineType;
use crate::src::copies::base::logging::CmpLTImpl_i32_usize;
use crate::src::execution::execution::Execution;
use crate::src::execution::stack_guard::{StackGuard, stack_guard_interrupt_level};
use crate::src::flags::flags::{FlagValue, FlagValues, v8_flags};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, indirect_handle_Isolate_ptr};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::NewDefaultJobHandle;
use crate::src::objects::casting::Cast_Smi_Object_Tagged;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::string::String_;
use crate::src::objects::union::JSAny;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::PrintF;
use crate::src::wasm::module_compiler::TriggerTierUp;
use crate::src::wasm::module_decoder::DecodeWasmModule;
use crate::src::wasm::streaming_decoder::{StreamingDecoder, StreamingDecoder_Finish_CachingInterface};
use crate::src::wasm::value_type::kWasmVoid;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::{
    kCodeSectionCode, kDataSectionCode, kExportSectionCode, kExternalFunction, kFunctionCode, kFunctionSectionCode,
    kI32Code, kTypeSectionCode, kUnknownSectionCode, kWasmFunctionTypeCode, kWasmMagic, kWasmVersion,
};
use crate::src::wasm::wasm_engine::{CompilationResultResolver, GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::{WasmFunction, WasmModule};
use crate::src::wasm::wasm_module_builder::{
    WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer, wasm_module_builder_import_encoding,
};
use crate::src::wasm::wasm_objects::{WasmExportedFunction, WasmInstanceObject, WasmModuleObject};
use crate::src::wasm::wasm_opcodes::{kExprEnd, kExprI32Add, kExprI32Const, kExprI64Const, kExprLocalGet, kExprNop};
use crate::src::wasm::wasm_result::{ErrorThrower, Result_};
use crate::src::wasm::wasm_serialization::WasmSerializer;
use crate::src::wasm::wasm_tier::execution_tier;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::src::base::vector::VectorOf_ZoneBuffer_ref;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::LoadStoreOpcodeOf;
use crate::test_::common::wasm::wasm_module_runner::GetExportedFunction;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_const_i8_ptr_string_ref;
use crate::test_::unittests::copies::lib::__algorithm::all_of::all_of_bbb5;
use crate::test_::unittests::copies::lib::__memory::shared_ptr::{
    __Cr_make_shared_MockTaskRunner_0_684_faca2, make_shared_TestResolver_8dca,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_MockJobHandle_a07a, make_unique_WasmModuleCompilation_0,
};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_557fd, __Cr_source_location___impl_value_de137,
    __Cr_source_location___impl_value_f8e48,
};
use crate::test_::unittests::copies::src::base::logging::CmpGEImpl_i32_u8;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_7d32;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithIsolateMixin, WithIsolateScopeMixin};
use crate::test_::unittests::wasm::wasm_runner::WithWasmTrapHandlerMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_79f0, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform {
    pub base: Platform,
    pub default_platform_: *mut Platform,
    pub no_stress_concurrent_allocation_: FlagScope<bool>,
    pub task_runner_: shared_ptr<MockPlatform_MockTaskRunner>,
    pub job_handles_: __Cr_unordered_set_MockJobHandle_ptr_0e0cc,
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
            &raw mut (*this).no_stress_concurrent_allocation_,
            &raw mut (*v8_flags.p()).stress_concurrent_allocation,
            false,
        );
        (*this).task_runner_ = __Cr_make_shared_MockTaskRunner_0_684_faca2();
        (*this).job_handles_ = __Cr_unordered_set_MockJobHandle_ptr_0e0cc::new();
        rt::check!(!(*this).default_platform_.is_null(), V8_Fatal, c"(default_platform_) != nullptr");
        V8::SetPlatformForTesting(this as *mut Platform);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let mut begin_1 = __Cr_unordered_set_MockJobHandle_ptr_0e0cc::__Cr_begin_aca29(&raw mut (*this).job_handles_);
        let end_1 = __Cr_unordered_set_MockJobHandle_ptr_0e0cc::__Cr_end_58833(&raw mut (*this).job_handles_);
        while __Cr_op_ne_T_T_abc4b::<*mut MockPlatform_MockJobHandle, *mut MockPlatform_MockJobHandle>(begin_1, end_1) {
            let job_handle = *begin_1.op_deref();
            MockPlatform_MockJobHandle::ResetPlatform(job_handle);
            __hash_const_iterator_1e82::op_inc(&raw mut begin_1);
        }
        if V8::GetCurrentPlatform() == this as *mut Platform {
            V8::SetPlatformForTesting((*this).default_platform_);
        }
        __Cr_unordered_set_MockJobHandle_ptr_0e0cc::__Cr_dtor_eee2f(&raw mut (*this).job_handles_);
        <shared_ptr<MockPlatform_MockTaskRunner>>::dtor(&raw mut (*this).task_runner_);
        FlagScope::<bool>::internal_dtor_04877(&raw mut (*this).no_stress_concurrent_allocation_);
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
        let mut job_handle = make_unique_MockJobHandle_a07a(&raw mut orig_job_handle, &mut { this });
        let _job_handle = rt::guard(&raw mut job_handle);
        __Cr_unordered_set_MockJobHandle_ptr_0e0cc::__Cr_insert_T_f7975(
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
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_de137.p() }),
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
        TaskRunner::PostDelayedTask(
            (*this).task_runner_.op_arrow() as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            delay_in_seconds,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f8e48.p() }),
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

    #[inline]
    pub unsafe fn ExecuteNestedTasks(this: *mut Self) {
        MockPlatform_MockTaskRunner::ExecuteNestedTasks((*this).task_runner_.op_arrow());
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
    pub non_nestable_tasks_: queue_unique_ptr_Task,
    pub delayed_tasks_: list_pair_unique_ptr_Task_TimeTicks,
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
        (*this).non_nestable_tasks_ = queue_unique_ptr_Task::new();
        list_pair_unique_ptr_Task_TimeTicks::ctor(&raw mut (*this).delayed_tasks_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        list_pair_unique_ptr_Task_TimeTicks::__Cr_dtor_40477(&raw mut (*this).delayed_tasks_);
        queue_unique_ptr_Task::__Cr_dtor_85011(&raw mut (*this).non_nestable_tasks_);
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
        let _lock_scope = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).tasks_lock_));
        queue_unique_ptr_Task::__Cr_push_T_ea41d(&raw mut (*this).non_nestable_tasks_, &raw mut task);
    }

    #[inline]
    pub unsafe fn PostDelayedTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        let _lock_scope = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).tasks_lock_));
        list_pair_unique_ptr_Task_TimeTicks::emplace_back_unique_ptr_Task_TimeTicks(
            &raw mut (*this).delayed_tasks_,
            &raw mut task,
            &mut TimeTicks::Now()
                .base
                .time_internal_op_add_TimeDelta_const_e8bf3(TimeDelta::FromSecondsD(delay_in_seconds)),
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
        TaskRunner::PostDelayedTask(
            this as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            delay_in_seconds,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_557fd.p() }),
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

    /// The test must call this repeatedly if delayed tasks were posted, until
    /// all such tasks have been executed.
    #[inline]
    pub unsafe fn ExecuteTasks(this: *mut Self) {
        Self::ExecuteTasksImpl(this, /* include_non_nestable */ true);
    }

    #[inline]
    pub unsafe fn ExecuteNestedTasks(this: *mut Self) {
        Self::ExecuteTasksImpl(this, /* include_non_nestable */ false);
    }

    #[inline]
    pub unsafe fn ExecuteTasksImpl(this: *mut Self, include_non_nestable: bool) {
        let mut tasks = queue_unique_ptr_Task::new();
        let _tasks = rt::guard(&raw mut tasks);
        loop {
            {
                let _lock_scope = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).tasks_lock_));
                queue_unique_ptr_Task::swap(&raw mut tasks, &raw mut (*this).tasks_);
                if include_non_nestable {
                    while !queue_unique_ptr_Task::__Cr_empty_const_db18b(&raw const (*this).non_nestable_tasks_) {
                        queue_unique_ptr_Task::__Cr_push_T_ea41d(
                            &raw mut tasks,
                            queue_unique_ptr_Task::__Cr_front_b235f::<64>(&raw mut (*this).non_nestable_tasks_),
                        );
                        queue_unique_ptr_Task::__Cr_pop_27120(&raw mut (*this).non_nestable_tasks_);
                    }
                }
                // Move all delayed tasks which are ready for execution to {tasks_}.
                let now = TimeTicks::Now();
                let mut it = list_pair_unique_ptr_Task_TimeTicks::begin(&raw mut (*this).delayed_tasks_);
                let end = list_pair_unique_ptr_Task_TimeTicks::end(&raw mut (*this).delayed_tasks_);
                while __Cr_op_ne_T_T_62e59::<pair<__Cr_unique_ptr_Task_abff1, TimeTicks>>(it, end) {
                    if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(
                        (*it.op_arrow()).second.base.op_cmp(now.base),
                        _CmpUnspecifiedParam { _empty: 0 },
                    ) {
                        __list_iterator_d5db::op_inc(&raw mut it);
                        continue;
                    }
                    queue_unique_ptr_Task::__Cr_push_T_ea41d(&raw mut tasks, &raw mut (*it.op_arrow()).first);
                    it = list_pair_unique_ptr_Task_TimeTicks::erase___list_const_iterator_ae61(
                        &raw mut (*this).delayed_tasks_,
                        __list_const_iterator_ae61::__Cr_new_T_0113b(it),
                    );
                }
            }
            // Stop if there are no tasks to execute. Otherwise execute the tasks,
            // then check again.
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
            __Cr_unordered_set_MockJobHandle_ptr_0e0cc::__Cr_erase_T_df66b(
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
    pub unsafe fn IsActive(this: *mut Self) -> bool {
        let this_1 = (*this).orig_handle_.op_arrow();
        ((**(this_1 as *const *const JobHandle_vtable)).IsActive)(this_1)
    }

    #[inline]
    pub unsafe fn IsValid(this: *mut Self) -> bool {
        let this_1 = (*this).orig_handle_.op_arrow();
        ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1)
    }
}

pub type CompilationState = i32;
pub mod compilation_state {
    pub const kPending: i32 = 0;
    pub const kFinished: i32 = 1;
    pub const kFailed: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResolver_vtable {
    pub OnCompilationSucceeded: unsafe fn(*mut TestResolver, usize),
    pub OnCompilationFailed: unsafe fn(*mut TestResolver, usize),
    pub destroy: unsafe fn(*mut TestResolver),
    pub delete: unsafe fn(*mut TestResolver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResolver {
    pub base: CompilationResultResolver,
    pub isolate_: *mut crate::src::execution::isolate::Isolate,
    pub state_: *mut CompilationState,
    pub error_message_: *mut basic_string<i8>,
    pub module_object_: *mut Handle<WasmModuleObject>,
}

pub static TestResolver_VTABLE: rt::Const<(rt::VTable<TestResolver_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestResolver_vtable {
        OnCompilationSucceeded: |p0, p1| unsafe { TestResolver::OnCompilationSucceeded(p0, rt::same_bytes(p1)) },
        OnCompilationFailed: |p0, p1| unsafe { TestResolver::OnCompilationFailed(p0, rt::same_bytes(p1)) },
        destroy: TestResolver::dtor,
        delete: |p0| unsafe {
            TestResolver::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl TestResolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompilationResultResolver::dtor(this as *mut CompilationResultResolver); }

    #[inline]
    pub unsafe fn new(
        isolate: *mut crate::src::execution::isolate::Isolate,
        state: *mut CompilationState,
        error_message: *mut basic_string<i8>,
        module_object: *mut Handle<WasmModuleObject>,
    ) -> Self {
        let mut this = Self {
            base: CompilationResultResolver::new(),
            isolate_: isolate,
            state_: state,
            error_message_: error_message,
            module_object_: module_object,
        };
        this.base.vptr = &raw const TestResolver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn OnCompilationSucceeded(this: *mut Self, module: DirectHandle<WasmModuleObject>) {
        *(*this).state_ = compilation_state::kFinished;
        *(*this).module_object_ = GlobalHandles::internal_Create_T_19_50ebd::<WasmModuleObject>(
            crate::src::execution::isolate::Isolate::global_handles((*this).isolate_),
            module.internal_op_deref_const_6bcd5(),
        );
    }

    #[inline]
    pub unsafe fn OnCompilationFailed(this: *mut Self, error_reason: DirectHandle<JSAny>) {
        *(*this).state_ = compilation_state::kFailed;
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
        // Print the error message, for easier debugging on tests that unexpectedly
        // fail compilation.
        PrintF(
            c"Compilation failed: %s\n".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295((*this).error_message_)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamTester {
    pub allocator_: AccountingAllocator,
    pub zone_: Zone,
    pub state_: CompilationState,
    pub error_message_: basic_string<i8>,
    /// This is always a global handle.
    pub module_object_: Handle<WasmModuleObject>,
    pub stream_: shared_ptr<StreamingDecoder>,
}

impl rt::Destroy for StreamTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut StreamTester) { StreamTester::dtor(this) }
}

impl StreamTester {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <shared_ptr<StreamingDecoder>>::dtor(&raw mut (*this).stream_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).error_message_);
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"StreamTester".as_ptr());
        (*this).state_ = compilation_state::kPending;
        <basic_string<i8>>::ctor(&raw mut (*this).error_message_);
        (*this).module_object_ = Handle::<WasmModuleObject>::new();
        (*this).stream_ = <shared_ptr<StreamingDecoder>>::__Cr_new_2f63b();
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        let features = WasmEnabledFeatures::FromIsolate(i_isolate);
        {
            rt::temp!(t_1, CompileTimeImports);
            rt::temp!(t_2, shared_ptr<TestResolver>);
            rt::temp!(t_3, shared_ptr<StreamingDecoder>);
            *t_3.p() = WasmEngine::StartStreamingCompilation(
                GetWasmEngine(),
                features,
                {
                    CompileTimeImports::ctor(t_1.p());
                    t_1.live()
                },
                c"WebAssembly.compileStreaming()".as_ptr(),
                <shared_ptr<CompilationResultResolver>>::__Cr_new_T_418_2498b::<TestResolver>({
                    *t_2.p() = make_shared_TestResolver_8dca(
                        i_isolate,
                        &raw mut (*this).state_,
                        &raw mut (*this).error_message_,
                        &raw mut (*this).module_object_,
                    );
                    t_2.live()
                }),
            );
            <shared_ptr<StreamingDecoder>>::__Cr_op_assign_T_9eac1(&raw mut (*this).stream_, t_3.live());
        }
        StreamingDecoder::InitializeIsolateSpecificInfo((*this).stream_.op_arrow(), i_isolate);
    }

    #[inline]
    pub unsafe fn stream(this: *const Self) -> shared_ptr<StreamingDecoder> {
        <shared_ptr<StreamingDecoder>>::__Cr_new_T_d58d3((*this).stream_)
    }

    /// Compiled module object, valid after successful compile.
    #[inline]
    pub unsafe fn module_object(this: *const Self) -> DirectHandle<WasmModuleObject> {
        rt::check!(!(*this).module_object_.base.is_null(), V8_Fatal, c"!module_object_.is_null()");
        DirectHandle::<WasmModuleObject>::internal_new_T_674_f08ef((*this).module_object_)
    }

    /// Compiled native module, valid after successful compile.
    #[inline]
    pub unsafe fn native_module(this: *const Self) -> CppGCManaged_Ptr<NativeModule> {
        WasmModuleObject::native_module(Self::module_object(this).op_arrow().internal_op_arrow_const_e867b().op_arrow())
    }

    /// Run all compiler tasks, both foreground and background tasks.
    #[inline]
    pub unsafe fn RunCompilerTasks(this: *mut Self) {
        MockPlatform::ExecuteTasks(V8::GetCurrentPlatform() as *mut MockPlatform);
    }

    #[inline]
    pub unsafe fn IsPromiseFulfilled(this: *mut Self) -> bool { (*this).state_ == compilation_state::kFinished }

    #[inline]
    pub unsafe fn IsPromiseRejected(this: *mut Self) -> bool { (*this).state_ == compilation_state::kFailed }

    #[inline]
    pub unsafe fn IsPromisePending(this: *mut Self) -> bool { (*this).state_ == compilation_state::kPending }

    #[inline]
    pub unsafe fn OnBytesReceived(this: *mut Self, start: *const u8, length: usize) {
        StreamingDecoder::OnBytesReceived(
            (*this).stream_.op_arrow(),
            base_Vector_d161b::<u8>::new_T_usize(start, length),
        );
    }

    #[inline]
    pub unsafe fn FinishStream(this: *mut Self) {
        StreamingDecoder::Finish((*this).stream_.op_arrow(), &mut rt::scoped(__Cr_function_703b7::<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>::__Cr_new_5da57()).0, false);
    }

    #[inline]
    pub unsafe fn FinishStreamWithCachedModuleBytes(this: *mut Self, cached_bytes: base_Vector_d161b<u8>) {
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>);
            StreamingDecoder::Finish(
                (*this).stream_.op_arrow(),
                {
                    __Cr_function_703b7::<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>::__Cr_ctor_Lambda_void_Lambda_647_7af7a(t_1.p(), StreamTester_FinishStreamWithCachedModuleBytes_Lambda { cached_bytes });
                    t_1.live()
                },
                false,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamTester_FinishStreamWithCachedModuleBytes_Lambda {
    pub cached_bytes: base_Vector_d161b<u8>,
}

impl StreamTester_FinishStreamWithCachedModuleBytes_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, caching_interface: *mut WasmStreaming_ModuleCachingInterface) {
        StreamingDecoder_Finish_CachingInterface::SetCachedCompiledModuleBytes(
            caching_interface as *mut StreamingDecoder_Finish_CachingInterface,
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_465_dbea9((*this).cached_bytes),
        );
    }
}

impl StreamTester {
    #[inline]
    pub unsafe fn SetHasCompiledModuleBytes(this: *mut Self) {
        StreamingDecoder::SetHasCompiledModuleBytes((*this).stream_.op_arrow());
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone_ }

    #[inline]
    pub unsafe fn error_message(this: *const Self) -> *const basic_string<i8> { &raw const (*this).error_message_ }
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

pub static kExportNames: rt::Const<[*const i8; 3]> = rt::Const::new([c"a".as_ptr(), c"b".as_ptr(), c"c".as_ptr()]);

/// Create a valid module with 3 functions.
pub unsafe fn GetValidModuleBytes(zone: *mut Zone) -> ZoneBuffer {
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
    let sigs = rt::room!(TestSignatures);
    rt::local!(builder, WasmModuleBuilder);
    WasmModuleBuilder::ctor(builder, zone);
    let _builder = rt::guard(builder);
    let mut i: u8 = 0;
    for export_name in rt::values_in(kExportNames.p()) {
        let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_iii());
        WasmFunctionBuilder::EmitCode(
            f,
            initializer_list::<u8> {
                __begin_: &[kExprLocalGet as u8, i, kExprEnd as u8] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        i = i.wrapping_add(1);
        let _cmp = CmpGEImpl_i32_u8(3, i);
        rt::check!(_cmp, V8_Fatal, c"3 >= ++i");
        WasmModuleBuilder::AddExport(
            builder,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(export_name),
            f,
        );
    }
    WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
    buffer
}

/// Create the same valid module as above and serialize it to test streaming
/// with compiled module caching.
pub unsafe fn GetValidCompiledModuleBytes(
    isolate: *mut Isolate,
    zone: *mut Zone,
    wire_bytes: ZoneBuffer,
) -> ZoneBuffer {
    // Use a tester to compile to a NativeModule.
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    StreamTester::OnBytesReceived(
        tester,
        ZoneBuffer::begin(&raw const wire_bytes),
        ZoneBuffer::size(&raw const wire_bytes),
    );
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseFulfilled(tester), V8_Fatal, c"tester.IsPromiseFulfilled()");
    let mut native_module = StreamTester::native_module(tester);
    let _native_module = rt::guard(&raw mut native_module);
    rt::check!(
        !CppGCManaged_Ptr::<NativeModule>::op_eq_mutrtcvoid(
            &raw const native_module,
            std::ptr::null_mut::<rt::c_void>()
        ),
        V8_Fatal,
        c"(native_module) != nullptr"
    );
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let mut exported_functions = vector_Handle_WasmExportedFunction::new();
    let _exported_functions = rt::guard(&raw mut exported_functions);
    {
        rt::local!(thrower, ErrorThrower);
        ErrorThrower::ctor(thrower, i_isolate, c"GetValidCompiledModuleBytes".as_ptr());
        let _thrower = rt::guard(thrower);
        let instance = WasmEngine::SyncInstantiate(
            GetWasmEngine(),
            i_isolate,
            thrower,
            StreamTester::module_object(tester),
            MaybeDirectHandle::<JSReceiver>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
        .ToHandleChecked();
        rt::check!(!ErrorThrower::error(thrower), V8_Fatal, c"!thrower.error()");
        // Call the exported functions repeatedly until they are all tiered up.
        for export_name in rt::values_in(kExportNames.p()) {
            vector_Handle_WasmExportedFunction::__Cr_push_back_T_780bf(
                &raw mut exported_functions,
                indirect_handle_Isolate_ptr::<WasmExportedFunction>(
                    GetExportedFunction(i_isolate, instance, export_name).ToHandleChecked(),
                    i_isolate,
                ),
            );
        }
    }
    loop {
        rt::local!(code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(code_ref_scope);
        let _code_ref_scope = rt::guard(code_ref_scope);
        let mut all_code: vector_WasmCode_ptr = {
            rt::temp!(t_1, pair<vector_WasmCode_ptr, vector_JsType>);
            NativeModule::SnapshotCodeTable(
                t_1.p(),
                CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module),
            );
            vector_WasmCode_ptr::__Cr_new_T_8c437(&raw mut (*t_1.live()).first)
        };
        let _all_code = rt::guard(&raw mut all_code);
        if all_of_bbb5(
            vector_WasmCode_ptr::begin(&raw mut all_code),
            vector_WasmCode_ptr::end(&raw mut all_code),
            GetValidCompiledModuleBytes_Lambda { _empty: 0 },
        ) {
            break;
        }
        let mut begin_2 = vector_Handle_WasmExportedFunction::begin(&raw mut exported_functions);
        let end_2 = vector_Handle_WasmExportedFunction::end(&raw mut exported_functions);
        while !__Cr_op_eq_T_T_bc68b::<Handle<WasmExportedFunction>>(begin_2, end_2) {
            let exported_function = DirectHandle::<WasmExportedFunction>::internal_new_T_674_f08ef(*begin_2.op_deref());
            let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                Execution::Call(
                    i_isolate,
                    DirectHandle::<Object>::new_T_669::<WasmExportedFunction>(exported_function),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                        FactoryBase::<Factory>::internal_undefined_value_cd139(
                            crate::src::execution::isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                        ),
                    ),
                    base_Vector_d161b::<DirectHandle<Object>>::new(),
                )
                .ToHandleChecked(),
            );
            rt::check!(
                IsSmi_Tagged_Object(return_value.internal_op_deref_const_1a7e3()),
                V8_Fatal,
                c"IsSmi(*return_value)"
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                0,
                Cast_Smi_Object_Tagged(return_value.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug())
                    .value(),
            );
            rt::check!(_cmp, V8_Fatal, c"0 == Cast<Smi>(*return_value).value()");
            __wrap_iter::<*mut Handle<WasmExportedFunction>>::__Cr_op_inc_0be8d(&raw mut begin_2);
        }
        StreamTester::RunCompilerTasks(tester);
    }
    // Serialize the NativeModule.
    rt::local!(serializer, WasmSerializer);
    WasmSerializer::ctor(serializer, CppGCManaged_Ptr::<NativeModule>::raw(&raw mut native_module));
    let _serializer = rt::guard(serializer);
    let size = WasmSerializer::GetSerializedNativeModuleSize(serializer);
    rt::local!(buffer, vector_JsType);
    vector_JsType::__Cr_ctor_usize_4b223(buffer, size);
    let _buffer = rt::guard(buffer);
    rt::check!(
        WasmSerializer::SerializeNativeModule(serializer, base_VectorOf_T_256_c0fd9::<u8>(buffer)),
        V8_Fatal,
        c"serializer.SerializeNativeModule(base::VectorOf(buffer))"
    );
    let mut result = ZoneBuffer::new(zone, size);
    ZoneBuffer::write(&raw mut result, vector_JsType::data(buffer), size);
    result
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetValidCompiledModuleBytes_Lambda {
    pub _empty: u8,
}

impl GetValidCompiledModuleBytes_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, code: *const WasmCode) -> bool {
        !code.is_null() && WasmCode::tier(code) == execution_tier::kTurbofan
    }
}

/// Test that all bytes arrive before doing any compilation. FinishStream is
/// called immediately.
pub unsafe fn RunStream_TestAllBytesArriveImmediatelyStreamFinishesFirst(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let buffer = GetValidModuleBytes(StreamTester::zone(tester));
    StreamTester::OnBytesReceived(
        tester,
        ZoneBuffer::begin(&raw const buffer),
        rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize,
    );
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseFulfilled(tester), V8_Fatal, c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // Test that all bytes arrive before doing any compilation. FinishStream is
        // called immediately.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that all bytes arrive before doing any compilation. FinishStream is
        // called immediately.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAllBytesArriveImmediatelyStreamFinishesFirst(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b9bc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    476,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                476,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                476,
            ),
            unique_ptr_b9bc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test,
                    >,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test,
                >::internal_new_7124d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test_vtable {
    pub destroy:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test),
    pub delete:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test),
    pub SetUp:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test),
    pub TearDown:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test),
    pub TestBody:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test_VTABLE:
    rt::Const<(
        rt::VTable<StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test_vtable>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody:
            StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) = &raw const StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test that all bytes arrive before doing any compilation. FinishStream is
        // called immediately.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that all bytes arrive before doing any compilation. FinishStream is
        // called immediately.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAllBytesArriveImmediatelyStreamFinishesFirst(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test_test_info_()
 {
    *StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e7f3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    476,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                476,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                476,
            ),
            unique_ptr_e7f3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test,
                    >,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test,
                >::internal_new_6cfe8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

/// Test that all bytes arrive before doing any compilation. FinishStream is
/// called after the compilation is done.
pub unsafe fn RunStream_TestAllBytesArriveAOTCompilerFinishesFirst(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let buffer = GetValidModuleBytes(StreamTester::zone(tester));
    StreamTester::OnBytesReceived(
        tester,
        ZoneBuffer::begin(&raw const buffer),
        rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize,
    );
    StreamTester::RunCompilerTasks(tester);
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseFulfilled(tester), V8_Fatal, c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that all bytes arrive before doing any compilation. FinishStream is
        // called after the compilation is done.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that all bytes arrive before doing any compilation. FinishStream is
        // called after the compilation is done.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAllBytesArriveAOTCompilerFinishesFirst(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a713);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestAllBytesArriveAOTCompilerFinishesFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    490,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                490,
            ),
            unique_ptr_a713::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test,
                >::internal_new_6de92());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestAllBytesArriveAOTCompilerFinishesFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test),
    pub TearDown:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test),
    pub TestBody:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // Test that all bytes arrive before doing any compilation. FinishStream is
        // called after the compilation is done.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that all bytes arrive before doing any compilation. FinishStream is
        // called after the compilation is done.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAllBytesArriveAOTCompilerFinishesFirst(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test_test_info_()
{
    *StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_db97);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    490,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                490,
            ),
            unique_ptr_db97::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test,
                    >,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test,
                >::internal_new_31fa5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub unsafe fn GetFunctionOffset(
    isolate: *mut crate::src::execution::isolate::Isolate,
    bytes: base_Vector_d161b<u8>,
    index: usize,
) -> usize {
    let mut unused_detected_features = WasmDetectedFeatures::new();
    rt::local!(result, Result_<shared_ptr<WasmModule>>);
    DecodeWasmModule(result, WasmEnabledFeatures::All(), bytes, false, &raw mut unused_detected_features);
    let _result = rt::guard(result);
    rt::check!(Result_::<shared_ptr<WasmModule>>::ok(result), V8_Fatal, c"result.ok()");
    let func = vector_WasmFunction::op_index(
        &raw mut (*(*Result_::<shared_ptr<WasmModule>>::value_const(result)).op_arrow()).functions,
        index,
    ) as *const WasmFunction;
    (*func).code.offset() as usize
}

/// Test that some functions come in the beginning, some come after some
/// functions already got compiled.
pub unsafe fn RunStream_TestCutAfterOneFunctionStreamFinishesFirst(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let mut buffer = GetValidModuleBytes(StreamTester::zone(tester));
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let offset = GetFunctionOffset(i_isolate, VectorOf_ZoneBuffer_ref(&raw mut buffer).to_Vector_const_u8_u8(), 1);
    StreamTester::OnBytesReceived(tester, ZoneBuffer::begin(&raw const buffer), offset);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromisePending(tester), V8_Fatal, c"tester.IsPromisePending()");
    StreamTester::OnBytesReceived(
        tester,
        ZoneBuffer::begin(&raw const buffer).add(offset),
        ZoneBuffer::size(&raw const buffer).wrapping_sub(offset),
    );
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseFulfilled(tester), V8_Fatal, c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestCutAfterOneFunctionStreamFinishesFirst(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b217);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestCutAfterOneFunctionStreamFinishesFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    515,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                515,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                515,
            ),
            unique_ptr_b217::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test,
                >::internal_new_ec583());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestCutAfterOneFunctionStreamFinishesFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test),
    pub TearDown:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test),
    pub TestBody:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestCutAfterOneFunctionStreamFinishesFirst(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test_test_info_()
{
    *StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e9c6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    515,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                515,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                515,
            ),
            unique_ptr_e9c6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test,
                    >,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test,
                >::internal_new_5288d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

/// Test that some functions come in the beginning, some come after some
/// functions already got compiled. Call FinishStream after the compilation is
/// done.
pub unsafe fn RunStream_TestCutAfterOneFunctionCompilerFinishesFirst(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let mut buffer = GetValidModuleBytes(StreamTester::zone(tester));
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let offset = GetFunctionOffset(i_isolate, VectorOf_ZoneBuffer_ref(&raw mut buffer).to_Vector_const_u8_u8(), 1);
    StreamTester::OnBytesReceived(tester, ZoneBuffer::begin(&raw const buffer), offset);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromisePending(tester), V8_Fatal, c"tester.IsPromisePending()");
    StreamTester::OnBytesReceived(
        tester,
        ZoneBuffer::begin(&raw const buffer).add(offset),
        ZoneBuffer::size(&raw const buffer).wrapping_sub(offset),
    );
    StreamTester::RunCompilerTasks(tester);
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseFulfilled(tester), V8_Fatal, c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled. Call FinishStream after the compilation is
        // done.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled. Call FinishStream after the compilation is
        // done.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestCutAfterOneFunctionCompilerFinishesFirst(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0151);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestCutAfterOneFunctionCompilerFinishesFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    533,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                533,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                533,
            ),
            unique_ptr_0151::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test,
                >::internal_new_4013a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestCutAfterOneFunctionCompilerFinishesFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test_vtable {
    pub destroy:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test),
    pub delete:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test),
    pub TearDown:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test),
    pub TestBody:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test_VTABLE: rt::Const<
    (rt::VTable<StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled. Call FinishStream after the compilation is
        // done.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled. Call FinishStream after the compilation is
        // done.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestCutAfterOneFunctionCompilerFinishesFirst(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test_test_info_()
 {
    *StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_db8c_7db8c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    533,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                533,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                533,
            ),
            __Cr_unique_ptr_db8c_7db8c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test,
                    >,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test,
                >::internal_new_84779());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

/// Create a module with an invalid global section.
pub unsafe fn GetModuleWithInvalidSection(zone: *mut Zone) -> ZoneBuffer {
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
    let sigs = rt::room!(TestSignatures);
    rt::local!(builder, WasmModuleBuilder);
    WasmModuleBuilder::ctor(builder, zone);
    let _builder = rt::guard(builder);
    // Add an invalid global to the module. The decoder will fail there.
    WasmModuleBuilder::AddGlobal(builder, kWasmVoid.base.to_ValueType(), true, WasmInitExpr::GlobalGet(12));
    let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_iii());
    WasmFunctionBuilder::EmitCode(
        f,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprEnd as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_iii());
    WasmFunctionBuilder::EmitCode(
        f,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 1, kExprEnd as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_iii());
    WasmFunctionBuilder::EmitCode(
        f,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 2, kExprEnd as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
    buffer
}

/// Test an error in a section, found by the ModuleDecoder.
pub unsafe fn RunStream_TestErrorInSectionStreamFinishesFirst(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let buffer = GetModuleWithInvalidSection(StreamTester::zone(tester));
    StreamTester::OnBytesReceived(
        tester,
        ZoneBuffer::begin(&raw const buffer),
        rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize,
    );
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseRejected(tester), V8_Fatal, c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test an error in a section, found by the ModuleDecoder.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test an error in a section, found by the ModuleDecoder.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestErrorInSectionStreamFinishesFirst(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7230);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestErrorInSectionStreamFinishesFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    573,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                573,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                573,
            ),
            unique_ptr_7230::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test,
                >::internal_new_c3ca7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestErrorInSectionStreamFinishesFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // Test an error in a section, found by the ModuleDecoder.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test an error in a section, found by the ModuleDecoder.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestErrorInSectionStreamFinishesFirst(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3ebc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestErrorInSectionStreamFinishesFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    573,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                573,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                573,
            ),
            unique_ptr_3ebc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test,
                >::internal_new_8f2f5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestErrorInSectionStreamFinishesFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub unsafe fn RunStream_TestErrorInSectionCompilerFinishesFirst(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let buffer = GetModuleWithInvalidSection(StreamTester::zone(tester));
    StreamTester::OnBytesReceived(
        tester,
        ZoneBuffer::begin(&raw const buffer),
        rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize,
    );
    StreamTester::RunCompilerTasks(tester);
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseRejected(tester), V8_Fatal, c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestErrorInSectionCompilerFinishesFirst(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0924_70924);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestErrorInSectionCompilerFinishesFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                585,
            ),
            __Cr_unique_ptr_0924_70924::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test,
                >::internal_new_a07f8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestErrorInSectionCompilerFinishesFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestErrorInSectionCompilerFinishesFirst(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_04e5_504e5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestErrorInSectionCompilerFinishesFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                585,
            ),
            __Cr_unique_ptr_04e5_504e5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test,
                    >,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test,
                >::internal_new_712da());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestErrorInSectionCompilerFinishesFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub unsafe fn RunStream_TestErrorInSectionWithCuts(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let buffer = GetModuleWithInvalidSection(StreamTester::zone(tester));
    let mut current = ZoneBuffer::begin(&raw const buffer) as *const u8;
    let mut remaining = rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize;
    while current < ZoneBuffer::end(&raw const buffer) as *const u8 {
        let size = remaining.min(10);
        StreamTester::OnBytesReceived(tester, current, size);
        StreamTester::RunCompilerTasks(tester);
        current = current.add(10);
        remaining = remaining.wrapping_sub(size);
    }
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseRejected(tester), V8_Fatal, c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestErrorInSectionWithCuts(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_794f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestErrorInSectionWithCuts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    597,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                597,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                597,
            ),
            unique_ptr_794f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test,
                >::internal_new_304bd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestErrorInSectionWithCuts_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestErrorInSectionWithCuts(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dccf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestErrorInSectionWithCuts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    597,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                597,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                597,
            ),
            unique_ptr_dccf::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test,
                >::internal_new_f2480());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestErrorInSectionWithCuts_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub unsafe fn GetModuleWithInvalidSectionSize(zone: *mut Zone) -> ZoneBuffer {
    // We get a valid module and overwrite the size of the first section with an
    // invalid value.
    let buffer = GetValidModuleBytes(zone);
    // 9 == 4 (wasm magic) + 4 (version) + 1 (section code)
    let section_size_address = ZoneBuffer::begin(&raw const buffer).add(9);
    // 0x808080800F is an invalid module size in leb encoding.
    *section_size_address.add(0) = 0x80;
    *section_size_address.add(1) = 0x80;
    *section_size_address.add(2) = 0x80;
    *section_size_address.add(3) = 0x80;
    *section_size_address.add(4) = 0x0F;
    buffer
}

pub unsafe fn RunStream_TestErrorInSectionSizeStreamFinishesFirst(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let buffer = GetModuleWithInvalidSectionSize(StreamTester::zone(tester));
    StreamTester::OnBytesReceived(
        tester,
        ZoneBuffer::begin(&raw const buffer),
        rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize,
    );
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseRejected(tester), V8_Fatal, c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestErrorInSectionSizeStreamFinishesFirst(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9d5d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestErrorInSectionSizeStreamFinishesFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    631,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                631,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                631,
            ),
            unique_ptr_9d5d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test,
                >::internal_new_75083());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestErrorInSectionSizeStreamFinishesFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestErrorInSectionSizeStreamFinishesFirst(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_04dc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestErrorInSectionSizeStreamFinishesFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    631,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                631,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                631,
            ),
            unique_ptr_04dc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test,
                    >,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test,
                >::internal_new_3628c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeStreamFinishesFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub unsafe fn RunStream_TestErrorInSectionSizeCompilerFinishesFirst(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let buffer = GetModuleWithInvalidSectionSize(StreamTester::zone(tester));
    StreamTester::OnBytesReceived(
        tester,
        ZoneBuffer::begin(&raw const buffer),
        rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize,
    );
    StreamTester::RunCompilerTasks(tester);
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseRejected(tester), V8_Fatal, c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestErrorInSectionSizeCompilerFinishesFirst(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_08ef);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestErrorInSectionSizeCompilerFinishesFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    641,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                641,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                641,
            ),
            unique_ptr_08ef::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test,
                >::internal_new_c5074());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestErrorInSectionSizeCompilerFinishesFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test_vtable {
    pub destroy:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test),
    pub TearDown:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test),
    pub TestBody:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test_VTABLE: rt::Const<
    (rt::VTable<StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestErrorInSectionSizeCompilerFinishesFirst(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test_test_info_()
{
    *StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fc20);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    641,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                641,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                641,
            ),
            unique_ptr_fc20::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test,
                    >,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test,
                >::internal_new_8b577());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub unsafe fn RunStream_TestErrorInSectionSizeWithCuts(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let buffer = GetModuleWithInvalidSectionSize(StreamTester::zone(tester));
    let mut current = ZoneBuffer::begin(&raw const buffer) as *const u8;
    let mut remaining = rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize;
    while current < ZoneBuffer::end(&raw const buffer) as *const u8 {
        let size = remaining.min(10);
        StreamTester::OnBytesReceived(tester, current, size);
        StreamTester::RunCompilerTasks(tester);
        current = current.add(10);
        remaining = remaining.wrapping_sub(size);
    }
    StreamTester::RunCompilerTasks(tester);
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseRejected(tester), V8_Fatal, c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestErrorInSectionSizeWithCuts(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f43a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestErrorInSectionSizeWithCuts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    652,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                652,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                652,
            ),
            unique_ptr_f43a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test,
                >::internal_new_27da7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestErrorInSectionSizeWithCuts_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestErrorInSectionSizeWithCuts(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4a4b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestErrorInSectionSizeWithCuts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    652,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                652,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                652,
            ),
            unique_ptr_4a4b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test,
                >::internal_new_59682());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestErrorInSectionSizeWithCuts_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

/// Test an error in the code section, found by the ModuleDecoder. The error is a
/// functions count in the code section which differs from the functions count in
/// the function section.
pub unsafe fn RunStream_TestErrorInCodeSectionDetectedByModuleDecoder(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let mut code: [u8; 5] = [
        /* body size */ 4 & (1u8 << 7).wrapping_sub(1),
        /* locals count */ 0 & (1u8 << 7).wrapping_sub(1),
        kExprLocalGet as u8,
        0,
        /* body */ kExprEnd as u8,
    ];
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestErrorInCodeSectionDetectedByModuleDecoder_bytes.p() as *const u8,
        rt::len(RunStream_TestErrorInCodeSectionDetectedByModuleDecoder_bytes.p()),
    );
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseRejected(tester), V8_Fatal, c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test an error in the code section, found by the ModuleDecoder. The error is a
        // functions count in the code section which differs from the functions count in
        // the function section.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test an error in the code section, found by the ModuleDecoder. The error is a
        // functions count in the code section which differs from the functions count in
        // the function section.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestErrorInCodeSectionDetectedByModuleDecoder(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_baaf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestErrorInCodeSectionDetectedByModuleDecoder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    674,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                674,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                674,
            ),
            unique_ptr_baaf::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test,
                >::internal_new_012f3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByModuleDecoder_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test_vtable {
    pub destroy:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test),
    pub delete:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test),
    pub SetUp:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test),
    pub TearDown:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test),
    pub TestBody:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test_VTABLE: rt::Const<
    (rt::VTable<StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // Test an error in the code section, found by the ModuleDecoder. The error is a
        // functions count in the code section which differs from the functions count in
        // the function section.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test an error in the code section, found by the ModuleDecoder. The error is a
        // functions count in the code section which differs from the functions count in
        // the function section.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestErrorInCodeSectionDetectedByModuleDecoder(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test_test_info_()
 {
    *StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e822);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    674,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                674,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                674,
            ),
            unique_ptr_e822::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test,
                    >,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test,
                >::internal_new_a0383());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestErrorInCodeSectionDetectedByModuleDecoder_bytes: rt::Const<[u8; 25]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    kCodeSectionCode as u8,
    ((1 + size_of::<[i8; 5]>() * 2) & ((1 << 7) - 1)) as u8,
    2 & ((1 << 7) - 1),
]);

pub unsafe fn RunStream_TestSectionOrderErrorWithEmptyCodeSection(platform: *mut MockPlatform, isolate: *mut Isolate) {
    // Valid: Export, then Code.
    // Invalid: Code, then Export.
    rt::local!(tester_valid, StreamTester);
    StreamTester::ctor(tester_valid, isolate);
    let _tester_valid = rt::guard(tester_valid);
    StreamTester::OnBytesReceived(
        tester_valid,
        RunStream_TestSectionOrderErrorWithEmptyCodeSection_valid.p() as *const u8,
        rt::len(RunStream_TestSectionOrderErrorWithEmptyCodeSection_valid.p()),
    );
    StreamTester::FinishStream(tester_valid);
    StreamTester::RunCompilerTasks(tester_valid);
    rt::check!(StreamTester::IsPromiseFulfilled(tester_valid), V8_Fatal, c"tester_valid.IsPromiseFulfilled()");
    rt::local!(tester_invalid, StreamTester);
    StreamTester::ctor(tester_invalid, isolate);
    let _tester_invalid = rt::guard(tester_invalid);
    StreamTester::OnBytesReceived(
        tester_invalid,
        RunStream_TestSectionOrderErrorWithEmptyCodeSection_invalid.p() as *const u8,
        rt::len(RunStream_TestSectionOrderErrorWithEmptyCodeSection_invalid.p()),
    );
    StreamTester::FinishStream(tester_invalid);
    StreamTester::RunCompilerTasks(tester_invalid);
    rt::check!(StreamTester::IsPromiseRejected(tester_invalid), V8_Fatal, c"tester_invalid.IsPromiseRejected()");
    let _cmp = CmpNEImpl_usize_usize(
        usize::MAX,
        <basic_string<i8>>::find_i8_ptr_usize_const(
            StreamTester::error_message(tester_invalid),
            c"unexpected section <Export>".as_ptr(),
            0,
        ),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"std::string::npos != tester_invalid.error_message().find(\"unexpected section <Export>\")"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestSectionOrderErrorWithEmptyCodeSection(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_532d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestSectionOrderErrorWithEmptyCodeSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    710,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                710,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                710,
            ),
            unique_ptr_532d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test,
                >::internal_new_f90e1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestSectionOrderErrorWithEmptyCodeSection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestSectionOrderErrorWithEmptyCodeSection(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5cc3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestSectionOrderErrorWithEmptyCodeSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    710,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                710,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                710,
            ),
            unique_ptr_5cc3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test,
                    >,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test,
                >::internal_new_0fba5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithEmptyCodeSection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

/// Valid: Export, then Code.
pub static RunStream_TestSectionOrderErrorWithEmptyCodeSection_valid: rt::Const<[u8; 14]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kExportSectionCode as u8,
    1,
    0 & ((1 << 7) - 1),
    kCodeSectionCode as u8,
    1,
    0 & ((1 << 7) - 1),
]);

/// Invalid: Code, then Export.
pub static RunStream_TestSectionOrderErrorWithEmptyCodeSection_invalid: rt::Const<[u8; 14]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kCodeSectionCode as u8,
    1,
    0 & ((1 << 7) - 1),
    kExportSectionCode as u8,
    1,
    0 & ((1 << 7) - 1),
]);

pub unsafe fn RunStream_TestSectionOrderErrorWithNonEmptyCodeSection(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    // Valid: Export, then Code.
    // Invalid: Code, then Export.
    rt::local!(tester_valid, StreamTester);
    StreamTester::ctor(tester_valid, isolate);
    let _tester_valid = rt::guard(tester_valid);
    StreamTester::OnBytesReceived(
        tester_valid,
        RunStream_TestSectionOrderErrorWithNonEmptyCodeSection_valid.p() as *const u8,
        rt::len(RunStream_TestSectionOrderErrorWithNonEmptyCodeSection_valid.p()),
    );
    StreamTester::FinishStream(tester_valid);
    StreamTester::RunCompilerTasks(tester_valid);
    rt::check!(StreamTester::IsPromiseFulfilled(tester_valid), V8_Fatal, c"tester_valid.IsPromiseFulfilled()");
    rt::local!(tester_invalid, StreamTester);
    StreamTester::ctor(tester_invalid, isolate);
    let _tester_invalid = rt::guard(tester_invalid);
    StreamTester::OnBytesReceived(
        tester_invalid,
        RunStream_TestSectionOrderErrorWithNonEmptyCodeSection_invalid.p() as *const u8,
        rt::len(RunStream_TestSectionOrderErrorWithNonEmptyCodeSection_invalid.p()),
    );
    StreamTester::FinishStream(tester_invalid);
    StreamTester::RunCompilerTasks(tester_invalid);
    rt::check!(StreamTester::IsPromiseRejected(tester_invalid), V8_Fatal, c"tester_invalid.IsPromiseRejected()");
    let _cmp = CmpNEImpl_usize_usize(
        usize::MAX,
        <basic_string<i8>>::find_i8_ptr_usize_const(
            StreamTester::error_message(tester_invalid),
            c"unexpected section <Export>".as_ptr(),
            0,
        ),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"std::string::npos != tester_invalid.error_message().find(\"unexpected section <Export>\")"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestSectionOrderErrorWithNonEmptyCodeSection(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e5d1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestSectionOrderErrorWithNonEmptyCodeSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    733,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                733,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                733,
            ),
            unique_ptr_e5d1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test,
                >::internal_new_a1ff1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestSectionOrderErrorWithNonEmptyCodeSection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test_vtable {
    pub destroy:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test),
    pub delete:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test),
    pub TearDown:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test),
    pub TestBody:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test_VTABLE: rt::Const<
    (rt::VTable<StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestSectionOrderErrorWithNonEmptyCodeSection(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test_test_info_()
 {
    *StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_41f0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    733,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                733,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                733,
            ),
            unique_ptr_41f0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test,
                    >,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test,
                >::internal_new_b9856());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

/// Valid: Export, then Code.
pub static RunStream_TestSectionOrderErrorWithNonEmptyCodeSection_valid: rt::Const<[u8; 27]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    4,
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    0,
    0,
    kFunctionSectionCode as u8,
    2,
    1 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    kExportSectionCode as u8,
    1,
    0 & ((1 << 7) - 1),
    kCodeSectionCode as u8,
    4,
    1 & ((1 << 7) - 1),
    2,
    0,
    kExprEnd as u8,
]);

/// Invalid: Code, then Export.
pub static RunStream_TestSectionOrderErrorWithNonEmptyCodeSection_invalid: rt::Const<[u8; 27]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    4,
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    0,
    0,
    kFunctionSectionCode as u8,
    2,
    1 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    kCodeSectionCode as u8,
    4,
    1 & ((1 << 7) - 1),
    2,
    0,
    kExprEnd as u8,
    kExportSectionCode as u8,
    1,
    0 & ((1 << 7) - 1),
]);

/// Test an error in the code section, found by the StreamingDecoder. The error
/// is an invalid function body size, so that there are not enough bytes in the
/// code section for the function body.
pub unsafe fn RunStream_TestErrorInCodeSectionDetectedByStreamingDecoder(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let mut code: [u8; 5] = [
        /* !!! invalid body size !!! */ 26 & (1u8 << 7).wrapping_sub(1),
        /* locals count */ 0 & (1u8 << 7).wrapping_sub(1),
        kExprLocalGet as u8,
        0,
        /* body */ kExprEnd as u8,
    ];
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestErrorInCodeSectionDetectedByStreamingDecoder_bytes.p() as *const u8,
        rt::len(RunStream_TestErrorInCodeSectionDetectedByStreamingDecoder_bytes.p()),
    );
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseRejected(tester), V8_Fatal, c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // Test an error in the code section, found by the StreamingDecoder. The error
        // is an invalid function body size, so that there are not enough bytes in the
        // code section for the function body.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test an error in the code section, found by the StreamingDecoder. The error
        // is an invalid function body size, so that there are not enough bytes in the
        // code section for the function body.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestErrorInCodeSectionDetectedByStreamingDecoder(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6ea2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestErrorInCodeSectionDetectedByStreamingDecoder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    765,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                765,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                765,
            ),
            unique_ptr_6ea2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test,
                    >,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test,
                >::internal_new_f9ee6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByStreamingDecoder_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test_vtable {
    pub destroy:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test),
    pub delete:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test),
    pub SetUp:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test),
    pub TearDown:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test),
    pub TestBody:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test_VTABLE:
    rt::Const<(
        rt::VTable<StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test_vtable>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody:
            StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) = &raw const StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test an error in the code section, found by the StreamingDecoder. The error
        // is an invalid function body size, so that there are not enough bytes in the
        // code section for the function body.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test an error in the code section, found by the StreamingDecoder. The error
        // is an invalid function body size, so that there are not enough bytes in the
        // code section for the function body.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestErrorInCodeSectionDetectedByStreamingDecoder(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test_test_info_()
 {
    *StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8742);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    765,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                765,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                765,
            ),
            unique_ptr_8742::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test,
                    >,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test,
                >::internal_new_bae5c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestErrorInCodeSectionDetectedByStreamingDecoder_bytes: rt::Const<[u8; 25]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    kCodeSectionCode as u8,
    ((1 + size_of::<[i8; 5]>() * 3) & ((1 << 7) - 1)) as u8,
    3 & ((1 << 7) - 1),
]);

/// Test an error in the code section, found by the Compiler. The error is an
/// invalid return type.
pub unsafe fn RunStream_TestErrorInCodeSectionDetectedByCompiler(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let mut code: [u8; 5] = [
        /* !!! invalid body size !!! */ 4 & (1u8 << 7).wrapping_sub(1),
        /* locals count */ 0 & (1u8 << 7).wrapping_sub(1),
        kExprLocalGet as u8,
        0,
        /* body */ kExprEnd as u8,
    ];
    let mut invalid_code: [u8; 5] = [
        /* !!! invalid body size !!! */ 4 & (1u8 << 7).wrapping_sub(1),
        /* locals count */ 0 & (1u8 << 7).wrapping_sub(1),
        kExprI64Const as u8,
        0,
        /* body */ kExprEnd as u8,
    ];
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestErrorInCodeSectionDetectedByCompiler_bytes.p() as *const u8,
        rt::len(RunStream_TestErrorInCodeSectionDetectedByCompiler_bytes.p()),
    );
    StreamTester::RunCompilerTasks(tester);
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::RunCompilerTasks(tester);
    StreamTester::OnBytesReceived(tester, &raw mut invalid_code as *const u8, rt::len(&raw const invalid_code));
    StreamTester::RunCompilerTasks(tester);
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::RunCompilerTasks(tester);
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseRejected(tester), V8_Fatal, c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test an error in the code section, found by the Compiler. The error is an
        // invalid return type.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test an error in the code section, found by the Compiler. The error is an
        // invalid return type.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestErrorInCodeSectionDetectedByCompiler(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_92aa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestErrorInCodeSectionDetectedByCompiler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    804,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                804,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                804,
            ),
            unique_ptr_92aa::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test,
                >::internal_new_8ba51());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestErrorInCodeSectionDetectedByCompiler_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // Test an error in the code section, found by the Compiler. The error is an
        // invalid return type.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test an error in the code section, found by the Compiler. The error is an
        // invalid return type.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestErrorInCodeSectionDetectedByCompiler(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dda8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestErrorInCodeSectionDetectedByCompiler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    804,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                804,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                804,
            ),
            unique_ptr_dda8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test,
                    >,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test,
                >::internal_new_82f17());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestErrorInCodeSectionDetectedByCompiler_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestErrorInCodeSectionDetectedByCompiler_bytes: rt::Const<[u8; 25]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    kCodeSectionCode as u8,
    ((1 + size_of::<[i8; 5]>() * 2 + size_of::<[i8; 5]>()) & ((1 << 7) - 1)) as u8,
    3 & ((1 << 7) - 1),
]);

/// Test Abort before any bytes arrive.
pub unsafe fn RunStream_TestAbortImmediately(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    StreamingDecoder::Abort(rt::scoped(StreamTester::stream(tester)).0.op_arrow());
    StreamTester::RunCompilerTasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortImmediately_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortImmediately_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortImmediately_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortImmediately_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortImmediately_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortImmediately_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortImmediately_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestAbortImmediately_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestAbortImmediately_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestAbortImmediately_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestAbortImmediately_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestAbortImmediately_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestAbortImmediately_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestAbortImmediately_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestAbortImmediately_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestAbortImmediately_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test Abort before any bytes arrive.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test Abort before any bytes arrive.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortImmediately(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestAbortImmediately_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestAbortImmediately_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestAbortImmediately_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6481);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestAbortImmediately".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    852,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                852,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                852,
            ),
            unique_ptr_6481::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StreamingCompilationTest_AsyncTestAbortImmediately_Test>>(
                    TestFactoryImpl::<StreamingCompilationTest_AsyncTestAbortImmediately_Test>::internal_new_520a3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestAbortImmediately_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test Abort before any bytes arrive.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test Abort before any bytes arrive.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortImmediately(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e033);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestAbortImmediately".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    852,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                852,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                852,
            ),
            unique_ptr_e033::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test,
                >::internal_new_b9c00());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestAbortImmediately_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

/// Test Abort within a section.
pub unsafe fn RunStream_TestAbortWithinSection1(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestAbortWithinSection1_bytes.p() as *const u8,
        rt::len(RunStream_TestAbortWithinSection1_bytes.p()),
    );
    StreamTester::RunCompilerTasks(tester);
    StreamingDecoder::Abort(rt::scoped(StreamTester::stream(tester)).0.op_arrow());
    StreamTester::RunCompilerTasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortWithinSection1_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortWithinSection1_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortWithinSection1_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortWithinSection1_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortWithinSection1_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortWithinSection1_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortWithinSection1_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestAbortWithinSection1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestAbortWithinSection1_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestAbortWithinSection1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestAbortWithinSection1_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestAbortWithinSection1_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestAbortWithinSection1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestAbortWithinSection1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestAbortWithinSection1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestAbortWithinSection1_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test Abort within a section.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test Abort within a section.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortWithinSection1(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestAbortWithinSection1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestAbortWithinSection1_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestAbortWithinSection1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1fd2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestAbortWithinSection1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    859,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                859,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                859,
            ),
            unique_ptr_1fd2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestAbortWithinSection1_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestAbortWithinSection1_Test,
                >::internal_new_495f8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestAbortWithinSection1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test Abort within a section.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test Abort within a section.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortWithinSection1(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2c8a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestAbortWithinSection1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    859,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                859,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                859,
            ),
            unique_ptr_2c8a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test,
                >::internal_new_77e8a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestAbortWithinSection1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestAbortWithinSection1_bytes: rt::Const<[u8; 11]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
]);

/// Test Abort within a section.
pub unsafe fn RunStream_TestAbortWithinSection2(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestAbortWithinSection2_bytes.p() as *const u8,
        rt::len(RunStream_TestAbortWithinSection2_bytes.p()),
    );
    StreamTester::RunCompilerTasks(tester);
    StreamingDecoder::Abort(rt::scoped(StreamTester::stream(tester)).0.op_arrow());
    StreamTester::RunCompilerTasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortWithinSection2_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortWithinSection2_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortWithinSection2_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortWithinSection2_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortWithinSection2_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortWithinSection2_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortWithinSection2_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestAbortWithinSection2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestAbortWithinSection2_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestAbortWithinSection2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestAbortWithinSection2_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestAbortWithinSection2_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestAbortWithinSection2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestAbortWithinSection2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestAbortWithinSection2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestAbortWithinSection2_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test Abort within a section.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test Abort within a section.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortWithinSection2(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestAbortWithinSection2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestAbortWithinSection2_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestAbortWithinSection2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c78c_2c78c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestAbortWithinSection2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    875,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                875,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                875,
            ),
            __Cr_unique_ptr_c78c_2c78c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestAbortWithinSection2_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestAbortWithinSection2_Test,
                >::internal_new_4f4b0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestAbortWithinSection2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test Abort within a section.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test Abort within a section.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortWithinSection2(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_05e3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestAbortWithinSection2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    875,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                875,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                875,
            ),
            unique_ptr_05e3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test,
                >::internal_new_015b5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestAbortWithinSection2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestAbortWithinSection2_bytes: rt::Const<[u8; 19]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
]);

/// Test Abort just before the code section.
pub unsafe fn RunStream_TestAbortAfterSection(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestAbortAfterSection_bytes.p() as *const u8,
        rt::len(RunStream_TestAbortAfterSection_bytes.p()),
    );
    StreamTester::RunCompilerTasks(tester);
    StreamingDecoder::Abort(rt::scoped(StreamTester::stream(tester)).0.op_arrow());
    StreamTester::RunCompilerTasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortAfterSection_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortAfterSection_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterSection_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterSection_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterSection_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterSection_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterSection_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestAbortAfterSection_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestAbortAfterSection_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestAbortAfterSection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestAbortAfterSection_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestAbortAfterSection_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestAbortAfterSection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestAbortAfterSection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestAbortAfterSection_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestAbortAfterSection_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test Abort just before the code section.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test Abort just before the code section.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortAfterSection(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestAbortAfterSection_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestAbortAfterSection_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestAbortAfterSection_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_72a6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestAbortAfterSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    895,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                895,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                895,
            ),
            unique_ptr_72a6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StreamingCompilationTest_AsyncTestAbortAfterSection_Test>>(
                    TestFactoryImpl::<StreamingCompilationTest_AsyncTestAbortAfterSection_Test>::internal_new_1bf95(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestAbortAfterSection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test Abort just before the code section.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test Abort just before the code section.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortAfterSection(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eed5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestAbortAfterSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    895,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                895,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                895,
            ),
            unique_ptr_eed5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test,
                >::internal_new_d6594());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestAbortAfterSection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestAbortAfterSection_bytes: rt::Const<[u8; 16]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
]);

/// Test Abort after the function count in the code section. The compiler tasks
/// execute before the abort.
pub unsafe fn RunStream_TestAbortAfterFunctionsCount1(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestAbortAfterFunctionsCount1_bytes.p() as *const u8,
        rt::len(RunStream_TestAbortAfterFunctionsCount1_bytes.p()),
    );
    StreamTester::RunCompilerTasks(tester);
    StreamingDecoder::Abort(rt::scoped(StreamTester::stream(tester)).0.op_arrow());
    StreamTester::RunCompilerTasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test Abort after the function count in the code section. The compiler tasks
        // execute before the abort.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test Abort after the function count in the code section. The compiler tasks
        // execute before the abort.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortAfterFunctionsCount1(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_775f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestAbortAfterFunctionsCount1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    912,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                912,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                912,
            ),
            unique_ptr_775f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test,
                >::internal_new_bed37());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test Abort after the function count in the code section. The compiler tasks
        // execute before the abort.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test Abort after the function count in the code section. The compiler tasks
        // execute before the abort.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortAfterFunctionsCount1(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8268);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestAbortAfterFunctionsCount1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    912,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                912,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                912,
            ),
            unique_ptr_8268::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test,
                >::internal_new_a132d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestAbortAfterFunctionsCount1_bytes: rt::Const<[u8; 25]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    kCodeSectionCode as u8,
    20 & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
]);

/// Test Abort after the function count in the code section. The compiler tasks
/// do not execute before the abort.
pub unsafe fn RunStream_TestAbortAfterFunctionsCount2(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestAbortAfterFunctionsCount2_bytes.p() as *const u8,
        rt::len(RunStream_TestAbortAfterFunctionsCount2_bytes.p()),
    );
    StreamingDecoder::Abort(rt::scoped(StreamTester::stream(tester)).0.op_arrow());
    StreamTester::RunCompilerTasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test Abort after the function count in the code section. The compiler tasks
        // do not execute before the abort.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test Abort after the function count in the code section. The compiler tasks
        // do not execute before the abort.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortAfterFunctionsCount2(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6501);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestAbortAfterFunctionsCount2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    938,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                938,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                938,
            ),
            unique_ptr_6501::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test,
                >::internal_new_107fc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestAbortAfterFunctionsCount2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test Abort after the function count in the code section. The compiler tasks
        // do not execute before the abort.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test Abort after the function count in the code section. The compiler tasks
        // do not execute before the abort.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortAfterFunctionsCount2(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5075);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestAbortAfterFunctionsCount2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    938,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                938,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                938,
            ),
            unique_ptr_5075::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test,
                >::internal_new_5f6c8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionsCount2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestAbortAfterFunctionsCount2_bytes: rt::Const<[u8; 25]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    kCodeSectionCode as u8,
    20 & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
]);

/// Test Abort after some functions got compiled. The compiler tasks execute
/// before the abort.
pub unsafe fn RunStream_TestAbortAfterFunctionGotCompiled1(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let mut code: [u8; 5] = [
        /* !!! invalid body size !!! */ 4 & (1u8 << 7).wrapping_sub(1),
        /* locals count */ 0 & (1u8 << 7).wrapping_sub(1),
        kExprLocalGet as u8,
        0,
        /* body */ kExprEnd as u8,
    ];
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestAbortAfterFunctionGotCompiled1_bytes.p() as *const u8,
        rt::len(RunStream_TestAbortAfterFunctionGotCompiled1_bytes.p()),
    );
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::RunCompilerTasks(tester);
    StreamingDecoder::Abort(rt::scoped(StreamTester::stream(tester)).0.op_arrow());
    StreamTester::RunCompilerTasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortAfterFunctionGotCompiled1(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3e05);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestAbortAfterFunctionGotCompiled1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    963,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                963,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                963,
            ),
            unique_ptr_3e05::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test,
                >::internal_new_18e9c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortAfterFunctionGotCompiled1(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c8e1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestAbortAfterFunctionGotCompiled1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    963,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                963,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                963,
            ),
            unique_ptr_c8e1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test,
                >::internal_new_966ea());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestAbortAfterFunctionGotCompiled1_bytes: rt::Const<[u8; 25]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    kCodeSectionCode as u8,
    20 & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
]);

/// Test Abort after some functions got compiled. The compiler tasks execute
/// before the abort.
pub unsafe fn RunStream_TestAbortAfterFunctionGotCompiled2(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let mut code: [u8; 5] = [
        /* !!! invalid body size !!! */ 4 & (1u8 << 7).wrapping_sub(1),
        /* locals count */ 0 & (1u8 << 7).wrapping_sub(1),
        kExprLocalGet as u8,
        0,
        /* body */ kExprEnd as u8,
    ];
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestAbortAfterFunctionGotCompiled2_bytes.p() as *const u8,
        rt::len(RunStream_TestAbortAfterFunctionGotCompiled2_bytes.p()),
    );
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamingDecoder::Abort(rt::scoped(StreamTester::stream(tester)).0.op_arrow());
    StreamTester::RunCompilerTasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortAfterFunctionGotCompiled2(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6b2a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestAbortAfterFunctionGotCompiled2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    997,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                997,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                997,
            ),
            unique_ptr_6b2a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test,
                >::internal_new_57e9e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestAbortAfterFunctionGotCompiled2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortAfterFunctionGotCompiled2(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_25ce);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestAbortAfterFunctionGotCompiled2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    997,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                997,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                997,
            ),
            unique_ptr_25ce::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test,
                >::internal_new_12f49());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestAbortAfterFunctionGotCompiled2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestAbortAfterFunctionGotCompiled2_bytes: rt::Const<[u8; 25]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    kCodeSectionCode as u8,
    20 & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
]);

/// Test Abort after all functions got compiled.
pub unsafe fn RunStream_TestAbortAfterCodeSection1(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let mut code: [u8; 5] = [
        /* body size */ 4 & (1u8 << 7).wrapping_sub(1),
        /* locals count */ 0 & (1u8 << 7).wrapping_sub(1),
        kExprLocalGet as u8,
        0,
        /* body */ kExprEnd as u8,
    ];
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestAbortAfterCodeSection1_bytes.p() as *const u8,
        rt::len(RunStream_TestAbortAfterCodeSection1_bytes.p()),
    );
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::RunCompilerTasks(tester);
    StreamingDecoder::Abort(rt::scoped(StreamTester::stream(tester)).0.op_arrow());
    StreamTester::RunCompilerTasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test Abort after all functions got compiled.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test Abort after all functions got compiled.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortAfterCodeSection1(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_47f4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestAbortAfterCodeSection1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1029,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1029,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1029,
            ),
            unique_ptr_47f4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test,
                >::internal_new_908de());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestAbortAfterCodeSection1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test Abort after all functions got compiled.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test Abort after all functions got compiled.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortAfterCodeSection1(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eef1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestAbortAfterCodeSection1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1029,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1029,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1029,
            ),
            unique_ptr_eef1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test,
                >::internal_new_445eb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestAbortAfterCodeSection1_bytes: rt::Const<[u8; 25]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    kCodeSectionCode as u8,
    ((1 + size_of::<[i8; 5]>() * 3) & ((1 << 7) - 1)) as u8,
    3 & ((1 << 7) - 1),
]);

/// Test Abort after all functions got compiled.
pub unsafe fn RunStream_TestAbortAfterCodeSection2(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let mut code: [u8; 5] = [
        /* body size */ 4 & (1u8 << 7).wrapping_sub(1),
        /* locals count */ 0 & (1u8 << 7).wrapping_sub(1),
        kExprLocalGet as u8,
        0,
        /* body */ kExprEnd as u8,
    ];
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestAbortAfterCodeSection2_bytes.p() as *const u8,
        rt::len(RunStream_TestAbortAfterCodeSection2_bytes.p()),
    );
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamingDecoder::Abort(rt::scoped(StreamTester::stream(tester)).0.op_arrow());
    StreamTester::RunCompilerTasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test Abort after all functions got compiled.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test Abort after all functions got compiled.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortAfterCodeSection2(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6d2c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestAbortAfterCodeSection2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1065,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1065,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1065,
            ),
            unique_ptr_6d2c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test,
                >::internal_new_43997());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestAbortAfterCodeSection2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test Abort after all functions got compiled.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test Abort after all functions got compiled.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortAfterCodeSection2(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5534);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestAbortAfterCodeSection2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1065,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1065,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1065,
            ),
            unique_ptr_5534::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test,
                >::internal_new_374d9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestAbortAfterCodeSection2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestAbortAfterCodeSection2_bytes: rt::Const<[u8; 25]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    kCodeSectionCode as u8,
    ((1 + size_of::<[i8; 5]>() * 3) & ((1 << 7) - 1)) as u8,
    3 & ((1 << 7) - 1),
]);

pub unsafe fn RunStream_TestAbortAfterCompilationError1(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let mut code: [u8; 5] = [
        /* !!! invalid body size !!! */ 4 & (1u8 << 7).wrapping_sub(1),
        /* locals count */ 0 & (1u8 << 7).wrapping_sub(1),
        kExprLocalGet as u8,
        0,
        /* body */ kExprEnd as u8,
    ];
    let mut invalid_code: [u8; 5] = [
        /* !!! invalid body size !!! */ 4 & (1u8 << 7).wrapping_sub(1),
        /* locals count */ 0 & (1u8 << 7).wrapping_sub(1),
        kExprI64Const as u8,
        0,
        /* body */ kExprEnd as u8,
    ];
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestAbortAfterCompilationError1_bytes.p() as *const u8,
        rt::len(RunStream_TestAbortAfterCompilationError1_bytes.p()),
    );
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::OnBytesReceived(tester, &raw mut invalid_code as *const u8, rt::len(&raw const invalid_code));
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::RunCompilerTasks(tester);
    StreamingDecoder::Abort(rt::scoped(StreamTester::stream(tester)).0.op_arrow());
    StreamTester::RunCompilerTasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortAfterCompilationError1(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ae81);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestAbortAfterCompilationError1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1099,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1099,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1099,
            ),
            unique_ptr_ae81::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test,
                >::internal_new_4417c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestAbortAfterCompilationError1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortAfterCompilationError1(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0e03);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestAbortAfterCompilationError1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1099,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1099,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1099,
            ),
            unique_ptr_0e03::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test,
                >::internal_new_92ad5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestAbortAfterCompilationError1_bytes: rt::Const<[u8; 25]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    kCodeSectionCode as u8,
    ((1 + size_of::<[i8; 5]>() * 2 + size_of::<[i8; 5]>()) & ((1 << 7) - 1)) as u8,
    3 & ((1 << 7) - 1),
]);

pub unsafe fn RunStream_TestAbortAfterCompilationError2(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let mut code: [u8; 5] = [
        /* !!! invalid body size !!! */ 4 & (1u8 << 7).wrapping_sub(1),
        /* locals count */ 0 & (1u8 << 7).wrapping_sub(1),
        kExprLocalGet as u8,
        0,
        /* body */ kExprEnd as u8,
    ];
    let mut invalid_code: [u8; 5] = [
        /* !!! invalid body size !!! */ 4 & (1u8 << 7).wrapping_sub(1),
        /* locals count */ 0 & (1u8 << 7).wrapping_sub(1),
        kExprI64Const as u8,
        0,
        /* body */ kExprEnd as u8,
    ];
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestAbortAfterCompilationError2_bytes.p() as *const u8,
        rt::len(RunStream_TestAbortAfterCompilationError2_bytes.p()),
    );
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::OnBytesReceived(tester, &raw mut invalid_code as *const u8, rt::len(&raw const invalid_code));
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamingDecoder::Abort(rt::scoped(StreamTester::stream(tester)).0.op_arrow());
    StreamTester::RunCompilerTasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortAfterCompilationError2(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7013);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestAbortAfterCompilationError2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1141,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1141,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1141,
            ),
            unique_ptr_7013::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test,
                >::internal_new_049dc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestAbortAfterCompilationError2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestAbortAfterCompilationError2(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_67fb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestAbortAfterCompilationError2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1141,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1141,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1141,
            ),
            unique_ptr_67fb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test,
                >::internal_new_1368e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestAbortAfterCompilationError2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestAbortAfterCompilationError2_bytes: rt::Const<[u8; 25]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    kCodeSectionCode as u8,
    ((1 + size_of::<[i8; 5]>() * 2 + size_of::<[i8; 5]>()) & ((1 << 7) - 1)) as u8,
    3 & ((1 << 7) - 1),
]);

pub unsafe fn RunStream_TestOnlyModuleHeader(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestOnlyModuleHeader_bytes.p() as *const u8,
        rt::len(RunStream_TestOnlyModuleHeader_bytes.p()),
    );
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseFulfilled(tester), V8_Fatal, c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestOnlyModuleHeader(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6e92);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestOnlyModuleHeader".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1182,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1182,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1182,
            ),
            unique_ptr_6e92::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test>>(
                    TestFactoryImpl::<StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test>::internal_new_78177(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestOnlyModuleHeader_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestOnlyModuleHeader(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9ac8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestOnlyModuleHeader".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1182,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1182,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1182,
            ),
            unique_ptr_9ac8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test,
                >::internal_new_f9dfc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestOnlyModuleHeader_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestOnlyModuleHeader_bytes: rt::Const<[u8; 8]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
]);

pub unsafe fn RunStream_TestModuleWithZeroFunctions(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestModuleWithZeroFunctions_bytes.p() as *const u8,
        rt::len(RunStream_TestModuleWithZeroFunctions_bytes.p()),
    );
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseFulfilled(tester), V8_Fatal, c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestModuleWithZeroFunctions(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1ec9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestModuleWithZeroFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1196,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1196,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1196,
            ),
            unique_ptr_1ec9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test,
                >::internal_new_fd31b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestModuleWithZeroFunctions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestModuleWithZeroFunctions(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1b52);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestModuleWithZeroFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1196,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1196,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1196,
            ),
            unique_ptr_1b52::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test,
                >::internal_new_32002());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestModuleWithZeroFunctions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestModuleWithZeroFunctions_bytes: rt::Const<[u8; 17]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    1 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    kFunctionSectionCode as u8,
    1 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    kCodeSectionCode as u8,
    1 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
]);

pub unsafe fn RunStream_TestModuleWithMultipleFunctions(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let mut code: [u8; 5] = [
        /* body size */ 4 & (1u8 << 7).wrapping_sub(1),
        /* locals count */ 0 & (1u8 << 7).wrapping_sub(1),
        kExprLocalGet as u8,
        0,
        /* body */ kExprEnd as u8,
    ];
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestModuleWithMultipleFunctions_bytes.p() as *const u8,
        rt::len(RunStream_TestModuleWithMultipleFunctions_bytes.p()),
    );
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::RunCompilerTasks(tester);
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseFulfilled(tester), V8_Fatal, c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestModuleWithMultipleFunctions(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_18c3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestModuleWithMultipleFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1218,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1218,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1218,
            ),
            unique_ptr_18c3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test,
                >::internal_new_05de2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestModuleWithMultipleFunctions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestModuleWithMultipleFunctions(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c656);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestModuleWithMultipleFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1218,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1218,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1218,
            ),
            unique_ptr_c656::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test,
                >::internal_new_fec00());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestModuleWithMultipleFunctions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestModuleWithMultipleFunctions_bytes: rt::Const<[u8; 25]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    kCodeSectionCode as u8,
    ((1 + size_of::<[i8; 5]>() * 3) & ((1 << 7) - 1)) as u8,
    3 & ((1 << 7) - 1),
]);

pub unsafe fn RunStream_TestModuleWithDataSection(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let mut code: [u8; 5] = [
        /* body size */ 4 & (1u8 << 7).wrapping_sub(1),
        /* locals count */ 0 & (1u8 << 7).wrapping_sub(1),
        kExprLocalGet as u8,
        0,
        /* body */ kExprEnd as u8,
    ];
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestModuleWithDataSection_bytes.p() as *const u8,
        rt::len(RunStream_TestModuleWithDataSection_bytes.p()),
    );
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::RunCompilerTasks(tester);
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestModuleWithDataSection_data_section.p() as *const u8,
        rt::len(RunStream_TestModuleWithDataSection_data_section.p()),
    );
    StreamTester::RunCompilerTasks(tester);
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseFulfilled(tester), V8_Fatal, c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestModuleWithDataSection_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestModuleWithDataSection_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithDataSection_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithDataSection_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithDataSection_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithDataSection_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithDataSection_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestModuleWithDataSection_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestModuleWithDataSection_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestModuleWithDataSection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestModuleWithDataSection_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestModuleWithDataSection_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestModuleWithDataSection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestModuleWithDataSection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestModuleWithDataSection_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestModuleWithDataSection_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestModuleWithDataSection(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestModuleWithDataSection_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestModuleWithDataSection_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestModuleWithDataSection_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2cc8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestModuleWithDataSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1254,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1254,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1254,
            ),
            unique_ptr_2cc8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestModuleWithDataSection_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestModuleWithDataSection_Test,
                >::internal_new_179eb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestModuleWithDataSection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestModuleWithDataSection(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5c1d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestModuleWithDataSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1254,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1254,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1254,
            ),
            unique_ptr_5c1d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test,
                >::internal_new_62aab());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestModuleWithDataSection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestModuleWithDataSection_bytes: rt::Const<[u8; 25]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    kCodeSectionCode as u8,
    ((1 + size_of::<[i8; 5]>() * 3) & ((1 << 7) - 1)) as u8,
    3 & ((1 << 7) - 1),
]);

pub static RunStream_TestModuleWithDataSection_data_section: rt::Const<[u8; 3]> =
    rt::Const::new([kDataSectionCode as u8, 1 & ((1 << 7) - 1), 0 & ((1 << 7) - 1)]);

/// Test that all bytes arrive before doing any compilation. FinishStream is
/// called immediately.
pub unsafe fn RunStream_TestModuleWithImportedFunction(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let mut buffer = ZoneBuffer::new(StreamTester::zone(tester), ZoneBuffer::kInitialSize);
    let sigs = rt::room!(TestSignatures);
    rt::local!(builder, WasmModuleBuilder);
    WasmModuleBuilder::ctor(builder, StreamTester::zone(tester));
    let _builder = rt::guard(builder);
    WasmModuleBuilder::AddImport_FunctionSig_ptr(
        builder,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"Test".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        TestSignatures::i_iii(),
        basic_string_view::<i8, char_traits_i8>::new(),
        false,
        wasm_module_builder_import_encoding::kRegular,
    );
    let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_iii());
    WasmFunctionBuilder::EmitCode(
        f,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprEnd as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
    StreamTester::OnBytesReceived(
        tester,
        ZoneBuffer::begin(&raw const buffer),
        rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize,
    );
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseFulfilled(tester), V8_Fatal, c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that all bytes arrive before doing any compilation. FinishStream is
        // called immediately.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that all bytes arrive before doing any compilation. FinishStream is
        // called immediately.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestModuleWithImportedFunction(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_351e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestModuleWithImportedFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1298,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1298,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1298,
            ),
            unique_ptr_351e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test,
                >::internal_new_e7d94());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestModuleWithImportedFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that all bytes arrive before doing any compilation. FinishStream is
        // called immediately.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that all bytes arrive before doing any compilation. FinishStream is
        // called immediately.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestModuleWithImportedFunction(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0176);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestModuleWithImportedFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1298,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1298,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1298,
            ),
            unique_ptr_0176::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test,
                >::internal_new_2d1ee());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestModuleWithImportedFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub unsafe fn RunStream_TestIncrementalCaching(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(scope_wasm_tier_up0, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(scope_wasm_tier_up0, &raw mut (*v8_flags.p()).wasm_tier_up, false);
    let _scope_wasm_tier_up0 = rt::guard(scope_wasm_tier_up0);
    let threshold: i32 = 10; // 10 bytes
    rt::local!(caching_threshold, FlagScope<i32>);
    FlagScope::<i32>::ctor(caching_threshold, &raw mut (*v8_flags.p()).wasm_caching_threshold, threshold);
    let _caching_threshold = rt::guard(caching_threshold);
    rt::local!(caching_hard_threshold, FlagScope<i32>);
    FlagScope::<i32>::ctor(caching_hard_threshold, &raw mut (*v8_flags.p()).wasm_caching_hard_threshold, threshold);
    let _caching_hard_threshold = rt::guard(caching_hard_threshold);
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let mut call_cache_counter: i32 = 0;
    {
        rt::temp!(t_2, shared_ptr<StreamingDecoder>);
        rt::temp!(t_1, __Cr_function_fn_7a52a);
        *t_2.p() = StreamTester::stream(tester);
        StreamingDecoder::SetMoreFunctionsCanBeSerializedCallback((*t_2.live()).op_arrow(), {
            __Cr_function_fn_7a52a::__Cr_ctor_Lambda_void_Lambda_647_75b39(
                t_1.p(),
                RunStream_TestIncrementalCaching_Lambda { call_cache_counter: &raw mut call_cache_counter },
            );
            t_1.live()
        });
    }
    let mut buffer = ZoneBuffer::new(StreamTester::zone(tester), ZoneBuffer::kInitialSize);
    let sigs = rt::room!(TestSignatures);
    rt::local!(builder, WasmModuleBuilder);
    WasmModuleBuilder::ctor(builder, StreamTester::zone(tester));
    let _builder = rt::guard(builder);
    WasmModuleBuilder::AddMemory(builder, 1);
    let mut function_names: [basic_string_view<i8, char_traits_i8>; 3] = [
        basic_string_view::<i8, char_traits_i8> { __data_: c"f0".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
        basic_string_view::<i8, char_traits_i8> { __data_: c"f1".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
        basic_string_view::<i8, char_traits_i8> { __data_: c"f2".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
    ];
    for i in 0..3i32 {
        let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::v_v());
        let mut store_mem: [u8; 20] = [
            kExprI32Const as u8,
            (52 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0x1234i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0x1234i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0x1234i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0x1234i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprI64Const as u8,
            (188 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0x123456789abcisize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0x123456789abcisize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0x123456789abcisize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0x123456789abcisize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0x123456789abcisize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0x123456789abcisize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0x123456789abcisize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0x123456789abcisize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0x123456789abcisize >> 63) & ((1 << 7) - 1)) as u8,
            LoadStoreOpcodeOf(MachineType::Int64(), true) as u8,
            0,
            0,
        ];
        let kStoreLength: u32 = 20;
        let _cmp = CmpEQImpl_usize(kStoreLength, rt::len(&raw const store_mem));
        rt::check!(_cmp, V8_Fatal, c"kStoreLength == (sizeof(ArraySizeHelper(store_mem)))");
        // Produce a store {threshold} many times to reach the caching threshold.
        let kCodeLength: u32 = 20 * 10 + 1;
        rt::local!(code, [u8; 201]);
        for j in 0..threshold {
            rt::memcpy_inline(
                (code as *mut u8).offset((j as u32 * kStoreLength) as isize) as *mut rt::c_void,
                &raw mut store_mem as *const rt::c_void,
                kStoreLength as usize,
            );
        }
        (*code)[200] = kExprEnd as u8;
        WasmFunctionBuilder::EmitCode_u8_ptr(f, code as *const u8, kCodeLength);
        WasmModuleBuilder::AddExport(
            builder,
            *(&raw mut function_names as *mut basic_string_view<i8, char_traits_i8>).offset(i as isize),
            f,
        );
    }
    WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
    StreamTester::OnBytesReceived(
        tester,
        ZoneBuffer::begin(&raw const buffer),
        rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize,
    );
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseFulfilled(tester), V8_Fatal, c"tester.IsPromiseFulfilled()");
    &mut rt::scoped(StreamTester::native_module(tester)).0 as *mut CppGCManaged_Ptr<NativeModule>;
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let instance: Handle<WasmInstanceObject>;
    {
        let script = WasmEngine::GetOrCreateScript(
            GetWasmEngine(),
            i_isolate,
            &rt::scoped(CppGCManaged_Ptr::<NativeModule>::internal_as_shared_ptr_8cdcb(
                &mut rt::scoped(StreamTester::native_module(tester)).0,
            ))
            .0,
            *RunStream_TestIncrementalCaching_kNoSourceUrl.p(),
        );
        let module_object = WasmModuleObject::New(i_isolate, script, MaybeDirectHandle::<Map>::new());
        rt::local!(thrower, ErrorThrower);
        ErrorThrower::ctor(thrower, i_isolate, c"Instantiation".as_ptr());
        let _thrower = rt::guard(thrower);
        // We instantiated before, so the second instantiation must also succeed:
        instance = indirect_handle_Isolate_ptr::<WasmInstanceObject>(
            WasmEngine::SyncInstantiate(
                GetWasmEngine(),
                i_isolate,
                thrower,
                module_object,
                MaybeDirectHandle::<JSReceiver>::new(),
                MaybeDirectHandle::<Map>::new(),
            )
            .ToHandleChecked(),
            i_isolate,
        );
        rt::check!(!ErrorThrower::error(thrower), V8_Fatal, c"!thrower.error()");
        rt::local!(code_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(code_scope);
        let _code_scope = rt::guard(code_scope);
        let mut module = StreamTester::native_module(tester);
        let _module = rt::guard(&raw mut module);
        rt::check!(
            NativeModule::GetCode(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module), 0).is_null()
                || WasmCode::is_liftoff(NativeModule::GetCode(
                    CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module),
                    0
                )),
            V8_Fatal,
            c"module->GetCode(0) == nullptr || module->GetCode(0)->is_liftoff()"
        );
        rt::check!(
            NativeModule::GetCode(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module), 1).is_null()
                || WasmCode::is_liftoff(NativeModule::GetCode(
                    CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module),
                    1
                )),
            V8_Fatal,
            c"module->GetCode(1) == nullptr || module->GetCode(1)->is_liftoff()"
        );
        rt::check!(
            NativeModule::GetCode(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module), 2).is_null()
                || WasmCode::is_liftoff(NativeModule::GetCode(
                    CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module),
                    2
                )),
            V8_Fatal,
            c"module->GetCode(2) == nullptr || module->GetCode(2)->is_liftoff()"
        );
        // No TurboFan compilation happened yet, and therefore no call to the cache.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, call_cache_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == call_cache_counter");
        TriggerTierUp(
            i_isolate,
            WasmInstanceObject::trusted_data(
                instance.internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(i_isolate),
            ),
            0,
        );
    }
    StreamTester::RunCompilerTasks(tester);
    let serialized_size: usize;
    {
        rt::local!(code_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(code_scope);
        let _code_scope_2 = rt::guard(code_scope);
        let mut module = StreamTester::native_module(tester);
        let _module_2 = rt::guard(&raw mut module);
        rt::check!(
            !WasmCode::is_liftoff(NativeModule::GetCode(
                CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module),
                0
            )),
            V8_Fatal,
            c"!module->GetCode(0)->is_liftoff()"
        );
        rt::check!(
            NativeModule::GetCode(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module), 1).is_null()
                || WasmCode::is_liftoff(NativeModule::GetCode(
                    CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module),
                    1
                )),
            V8_Fatal,
            c"module->GetCode(1) == nullptr || module->GetCode(1)->is_liftoff()"
        );
        rt::check!(
            NativeModule::GetCode(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module), 2).is_null()
                || WasmCode::is_liftoff(NativeModule::GetCode(
                    CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module),
                    2
                )),
            V8_Fatal,
            c"module->GetCode(2) == nullptr || module->GetCode(2)->is_liftoff()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, call_cache_counter);
        rt::check!(_cmp, V8_Fatal, c"1 == call_cache_counter");
        {
            rt::local!(serializer, WasmSerializer);
            WasmSerializer::ctor(
                serializer,
                CppGCManaged_Ptr::<NativeModule>::raw(&mut rt::scoped(StreamTester::native_module(tester)).0),
            );
            let _serializer = rt::guard(serializer);
            serialized_size = WasmSerializer::GetSerializedNativeModuleSize(serializer);
        }
        TriggerTierUp(
            i_isolate,
            WasmInstanceObject::trusted_data(
                instance.internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(i_isolate),
            ),
            1,
        );
    }
    StreamTester::RunCompilerTasks(tester);
    {
        rt::local!(code_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(code_scope);
        let _code_scope_3 = rt::guard(code_scope);
        let mut module = StreamTester::native_module(tester);
        let _module_3 = rt::guard(&raw mut module);
        rt::check!(
            !WasmCode::is_liftoff(NativeModule::GetCode(
                CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module),
                0
            )),
            V8_Fatal,
            c"!module->GetCode(0)->is_liftoff()"
        );
        rt::check!(
            !WasmCode::is_liftoff(NativeModule::GetCode(
                CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module),
                1
            )),
            V8_Fatal,
            c"!module->GetCode(1)->is_liftoff()"
        );
        rt::check!(
            NativeModule::GetCode(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module), 2).is_null()
                || WasmCode::is_liftoff(NativeModule::GetCode(
                    CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module),
                    2
                )),
            V8_Fatal,
            c"module->GetCode(2) == nullptr || module->GetCode(2)->is_liftoff()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, call_cache_counter);
        rt::check!(_cmp, V8_Fatal, c"2 == call_cache_counter");
        {
            rt::local!(serializer, WasmSerializer);
            WasmSerializer::ctor(
                serializer,
                CppGCManaged_Ptr::<NativeModule>::raw(&mut rt::scoped(StreamTester::native_module(tester)).0),
            );
            let _serializer_2 = rt::guard(serializer);
            let _cmp =
                CmpLTImpl_usize_usize(serialized_size, WasmSerializer::GetSerializedNativeModuleSize(serializer));
            rt::check!(_cmp, V8_Fatal, c"serialized_size < serializer.GetSerializedNativeModuleSize()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestIncrementalCaching_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestIncrementalCaching_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestIncrementalCaching_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestIncrementalCaching_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestIncrementalCaching_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestIncrementalCaching_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestIncrementalCaching_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestIncrementalCaching_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestIncrementalCaching_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestIncrementalCaching_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestIncrementalCaching_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestIncrementalCaching_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestIncrementalCaching_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestIncrementalCaching_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestIncrementalCaching_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestIncrementalCaching_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestIncrementalCaching(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestIncrementalCaching_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestIncrementalCaching_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestIncrementalCaching_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9432);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestIncrementalCaching".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1318,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1318,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1318,
            ),
            unique_ptr_9432::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestIncrementalCaching_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestIncrementalCaching_Test,
                >::internal_new_5627d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestIncrementalCaching_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestIncrementalCaching(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d87b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestIncrementalCaching".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1318,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1318,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1318,
            ),
            unique_ptr_d87b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test,
                >::internal_new_58acc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestIncrementalCaching_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStream_TestIncrementalCaching_Lambda {
    pub call_cache_counter: *mut i32,
}

impl RunStream_TestIncrementalCaching_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, native_module: *const shared_ptr<NativeModule>) {
        *(*this).call_cache_counter = (*(*this).call_cache_counter).wrapping_add(1);
    }
}

pub static RunStream_TestIncrementalCaching_kNoSourceUrl: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: rt::EMPTY.as_ptr(),
        __size_: 0,
        _of: std::marker::PhantomData,
    });

pub unsafe fn RunStream_TestModuleWithErrorAfterDataSection(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestModuleWithErrorAfterDataSection_bytes.p() as *const u8,
        rt::len(RunStream_TestModuleWithErrorAfterDataSection_bytes.p()),
    );
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseRejected(tester), V8_Fatal, c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestModuleWithErrorAfterDataSection(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a5a0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestModuleWithErrorAfterDataSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1420,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1420,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1420,
            ),
            unique_ptr_a5a0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test,
                >::internal_new_8cc3e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestModuleWithErrorAfterDataSection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestModuleWithErrorAfterDataSection(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5ce4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestModuleWithErrorAfterDataSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1420,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1420,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1420,
            ),
            unique_ptr_5ce4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test,
                >::internal_new_02735());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestModuleWithErrorAfterDataSection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestModuleWithErrorAfterDataSection_bytes: rt::Const<[u8; 33]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    2 & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    0,
    kCodeSectionCode as u8,
    6 & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    4 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    kExprLocalGet as u8,
    0,
    kExprEnd as u8,
    kDataSectionCode as u8,
    1 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    kUnknownSectionCode as u8,
    1 & ((1 << 7) - 1),
]);

/// Test that cached bytes work.
pub unsafe fn RunStream_TestDeserializationBypassesCompilation(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let wire_bytes = GetValidModuleBytes(StreamTester::zone(tester));
    let mut module_bytes = GetValidCompiledModuleBytes(isolate, StreamTester::zone(tester), wire_bytes);
    StreamTester::SetHasCompiledModuleBytes(tester);
    StreamTester::OnBytesReceived(
        tester,
        ZoneBuffer::begin(&raw const wire_bytes),
        ZoneBuffer::size(&raw const wire_bytes),
    );
    StreamTester::FinishStreamWithCachedModuleBytes(
        tester,
        VectorOf_ZoneBuffer_ref(&raw mut module_bytes).to_Vector_const_u8_u8(),
    );
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseFulfilled(tester), V8_Fatal, c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that cached bytes work.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that cached bytes work.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestDeserializationBypassesCompilation(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1a27);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestDeserializationBypassesCompilation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1455,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1455,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1455,
            ),
            unique_ptr_1a27::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test,
                >::internal_new_189e8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestDeserializationBypassesCompilation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // Test that cached bytes work.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that cached bytes work.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestDeserializationBypassesCompilation(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_29fc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestDeserializationBypassesCompilation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1455,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1455,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1455,
            ),
            unique_ptr_29fc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test,
                >::internal_new_fb76b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestDeserializationBypassesCompilation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

/// Test that bad cached bytes don't cause compilation of wire bytes to fail.
pub unsafe fn RunStream_TestDeserializationFails(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let wire_bytes = GetValidModuleBytes(StreamTester::zone(tester));
    let mut module_bytes = GetValidCompiledModuleBytes(isolate, StreamTester::zone(tester), wire_bytes);
    // corrupt header
    let first_byte = *ZoneBuffer::begin(&raw const module_bytes);
    ZoneBuffer::patch_u8(&raw mut module_bytes, 0, first_byte.wrapping_add(1));
    StreamTester::SetHasCompiledModuleBytes(tester);
    StreamTester::OnBytesReceived(
        tester,
        ZoneBuffer::begin(&raw const wire_bytes),
        ZoneBuffer::size(&raw const wire_bytes),
    );
    StreamTester::FinishStreamWithCachedModuleBytes(
        tester,
        VectorOf_ZoneBuffer_ref(&raw mut module_bytes).to_Vector_const_u8_u8(),
    );
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseFulfilled(tester), V8_Fatal, c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestDeserializationFails_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestDeserializationFails_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestDeserializationFails_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestDeserializationFails_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestDeserializationFails_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestDeserializationFails_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestDeserializationFails_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestDeserializationFails_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestDeserializationFails_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestDeserializationFails_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestDeserializationFails_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestDeserializationFails_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestDeserializationFails_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestDeserializationFails_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestDeserializationFails_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestDeserializationFails_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test that bad cached bytes don't cause compilation of wire bytes to fail.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that bad cached bytes don't cause compilation of wire bytes to fail.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestDeserializationFails(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestDeserializationFails_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestDeserializationFails_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestDeserializationFails_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9e7d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestDeserializationFails".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1470,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1470,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1470,
            ),
            unique_ptr_9e7d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestDeserializationFails_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestDeserializationFails_Test,
                >::internal_new_e1bbc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestDeserializationFails_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that bad cached bytes don't cause compilation of wire bytes to fail.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that bad cached bytes don't cause compilation of wire bytes to fail.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestDeserializationFails(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0242);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestDeserializationFails".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1470,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1470,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1470,
            ),
            unique_ptr_0242::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test,
                >::internal_new_716aa());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestDeserializationFails_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

/// Test that a non-empty function section with a missing code section fails.
pub unsafe fn RunStream_TestFunctionSectionWithoutCodeSection(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestFunctionSectionWithoutCodeSection_bytes.p() as *const u8,
        rt::len(RunStream_TestFunctionSectionWithoutCodeSection_bytes.p()),
    );
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseRejected(tester), V8_Fatal, c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that a non-empty function section with a missing code section fails.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that a non-empty function section with a missing code section fails.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestFunctionSectionWithoutCodeSection(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1dcc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestFunctionSectionWithoutCodeSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1488,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1488,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1488,
            ),
            unique_ptr_1dcc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test,
                >::internal_new_bc085());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestFunctionSectionWithoutCodeSection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // Test that a non-empty function section with a missing code section fails.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that a non-empty function section with a missing code section fails.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestFunctionSectionWithoutCodeSection(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1215);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestFunctionSectionWithoutCodeSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1488,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1488,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1488,
            ),
            unique_ptr_1215::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test,
                >::internal_new_c12fe());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestFunctionSectionWithoutCodeSection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestFunctionSectionWithoutCodeSection_bytes: rt::Const<[u8; 22]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
]);

pub unsafe fn RunStream_TestMoreFunctionsCanBeSerializedCallback(platform: *mut MockPlatform, isolate: *mut Isolate) {
    // The "more functions can be serialized" callback will only be triggered with
    // dynamic tiering, so skip this test if dynamic tiering is disabled.
    if !(*v8_flags.p()).wasm_dynamic_tiering.to_bool() {
        return;
    }
    // Reduce the caching threshold to 10 bytes so that our three small functions
    // trigger caching.
    rt::local!(caching_threshold, FlagScope<i32>);
    FlagScope::<i32>::ctor(caching_threshold, &raw mut (*v8_flags.p()).wasm_caching_threshold, 10);
    let _caching_threshold = rt::guard(caching_threshold);
    rt::local!(caching_hard_threshold, FlagScope<i32>);
    FlagScope::<i32>::ctor(caching_hard_threshold, &raw mut (*v8_flags.p()).wasm_caching_hard_threshold, 10);
    let _caching_hard_threshold = rt::guard(caching_hard_threshold);
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let mut callback_called = false;
    {
        rt::temp!(t_2, shared_ptr<StreamingDecoder>);
        rt::temp!(t_1, __Cr_function_fn_7a52a);
        *t_2.p() = StreamTester::stream(tester);
        StreamingDecoder::SetMoreFunctionsCanBeSerializedCallback((*t_2.live()).op_arrow(), {
            __Cr_function_fn_7a52a::__Cr_ctor_Lambda_void_Lambda_647_02171(
                t_1.p(),
                RunStream_TestMoreFunctionsCanBeSerializedCallback_Lambda { callback_called: &raw mut callback_called },
            );
            t_1.live()
        });
    }
    let mut code: [u8; 5] = [
        /* body */ 4,
        /* locals count */ 0 & (1u8 << 7).wrapping_sub(1),
        kExprLocalGet as u8,
        0,
        kExprEnd as u8,
    ];
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestMoreFunctionsCanBeSerializedCallback_bytes.p() as *const u8,
        rt::len(RunStream_TestMoreFunctionsCanBeSerializedCallback_bytes.p()),
    );
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseFulfilled(tester), V8_Fatal, c"tester.IsPromiseFulfilled()");
    // Continue executing functions (eventually triggering tier-up) until the
    // callback is called at least once.
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let mut exported_functions = vector_Handle_WasmExportedFunction::new();
    let _exported_functions = rt::guard(&raw mut exported_functions);
    {
        rt::local!(thrower, ErrorThrower);
        ErrorThrower::ctor(thrower, i_isolate, c"TestMoreFunctionsCanBeSerializedCallback".as_ptr());
        let _thrower = rt::guard(thrower);
        let instance = WasmEngine::SyncInstantiate(
            GetWasmEngine(),
            i_isolate,
            thrower,
            StreamTester::module_object(tester),
            MaybeDirectHandle::<JSReceiver>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
        .ToHandleChecked();
        rt::check!(!ErrorThrower::error(thrower), V8_Fatal, c"!thrower.error()");
        {
            let mut t_3 = rt::room!([*const i8; 3]);
            *(&raw mut t_3 as *mut *const i8) = c"a".as_ptr();
            *(&raw mut t_3 as *mut *const i8).add(1) = c"b".as_ptr();
            *(&raw mut t_3 as *mut *const i8).add(2) = c"c".as_ptr();
            let range_1 = initializer_list::<*const i8> { __begin_: &raw mut t_3 as *const *const i8, __size_: 3 };
            for function_name in rt::values(range_1.begin(), range_1.end()) {
                vector_Handle_WasmExportedFunction::__Cr_push_back_T_780bf(
                    &raw mut exported_functions,
                    indirect_handle_Isolate_ptr::<WasmExportedFunction>(
                        GetExportedFunction(i_isolate, instance, function_name).ToHandleChecked(),
                        i_isolate,
                    ),
                );
            }
        }
    }
    // If Liftoff is enabled, then the callback should only be called after
    // tiering up.
    rt::check!(
        !(*v8_flags.p()).liftoff.to_bool() || !callback_called,
        V8_Fatal,
        c"v8_flags.liftoff implies !callback_called"
    );
    while !callback_called {
        let mut begin_2 = vector_Handle_WasmExportedFunction::begin(&raw mut exported_functions);
        let end_2 = vector_Handle_WasmExportedFunction::end(&raw mut exported_functions);
        while !__Cr_op_eq_T_T_bc68b::<Handle<WasmExportedFunction>>(begin_2, end_2) {
            let exported_function = DirectHandle::<WasmExportedFunction>::internal_new_T_674_f08ef(*begin_2.op_deref());
            Execution::Call(
                i_isolate,
                DirectHandle::<Object>::new_T_669::<WasmExportedFunction>(exported_function),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(
                        crate::src::execution::isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                    ),
                ),
                base_Vector_d161b::<DirectHandle<Object>>::new(),
            )
            .Check();
            __wrap_iter::<*mut Handle<WasmExportedFunction>>::__Cr_op_inc_0be8d(&raw mut begin_2);
        }
        StreamTester::RunCompilerTasks(tester);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestMoreFunctionsCanBeSerializedCallback(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7d23);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestMoreFunctionsCanBeSerializedCallback".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1513,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1513,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1513,
            ),
            unique_ptr_7d23::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test,
                >::internal_new_4f01f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallback_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestMoreFunctionsCanBeSerializedCallback(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4c9d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestMoreFunctionsCanBeSerializedCallback".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1513,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1513,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1513,
            ),
            unique_ptr_4c9d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test,
                    >,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test,
                >::internal_new_8298e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallback_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStream_TestMoreFunctionsCanBeSerializedCallback_Lambda {
    pub callback_called: *mut bool,
}

impl RunStream_TestMoreFunctionsCanBeSerializedCallback_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut module: shared_ptr<NativeModule>) {
        let _module = rt::guard(&raw mut module);
        *(*this).callback_called = true;
    }
}

pub static RunStream_TestMoreFunctionsCanBeSerializedCallback_bytes: rt::Const<[u8; 40]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    6,
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    4,
    3 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    kExportSectionCode as u8,
    13,
    3 & ((1 << 7) - 1),
    1,
    b'a',
    kExternalFunction,
    0 & ((1 << 7) - 1),
    1,
    b'b',
    kExternalFunction,
    1 & ((1 << 7) - 1),
    1,
    b'c',
    kExternalFunction,
    2 & ((1 << 7) - 1),
    kCodeSectionCode as u8,
    ((1 + size_of::<[i8; 5]>() * 3) & ((1 << 7) - 1)) as u8,
    3 & ((1 << 7) - 1),
]);

pub unsafe fn RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    // The "more functions can be serialized" callback will only be triggered with
    // dynamic tiering, so skip this test if dynamic tiering is disabled.
    if !(*v8_flags.p()).wasm_dynamic_tiering.to_bool() {
        return;
    }
    // Reduce the caching threshold to 10 bytes so that our three small functions
    // trigger caching.
    rt::local!(caching_threshold, FlagScope<i32>);
    FlagScope::<i32>::ctor(caching_threshold, &raw mut (*v8_flags.p()).wasm_caching_threshold, 10);
    let _caching_threshold = rt::guard(caching_threshold);
    rt::local!(caching_hard_threshold, FlagScope<i32>);
    FlagScope::<i32>::ctor(caching_hard_threshold, &raw mut (*v8_flags.p()).wasm_caching_hard_threshold, 10);
    let _caching_hard_threshold = rt::guard(caching_hard_threshold);
    // Set the caching timeout to 10ms.
    let kCachingTimeoutMs: i32 = 10;
    rt::local!(caching_timeout, FlagScope<i32>);
    FlagScope::<i32>::ctor(caching_timeout, &raw mut (*v8_flags.p()).wasm_caching_timeout_ms, kCachingTimeoutMs);
    let _caching_timeout = rt::guard(caching_timeout);
    // Timeouts used in the test below.
    // 1) A very generous timeout during which we expect the caching callback to
    // be called. Some bots are really slow here, especially when executing other
    // tests in parallel, so choose a really large timeout. As we do not expect to
    // run into this timeout, this does not increase test execution time.
    let caching_expected_timeout_ms: i32 = 10_000;
    // 2) A smaller timeout during which we *do not* expect another caching event.
    // We expect to run into this timeout, so do not choose it too long. Also,
    // running into this timeout because it was chosen too small will only make
    // the test pass (flakily), so it is not too critical.
    let no_caching_expected_timeout_ms: i32 = 2 * 10;
    // Use a semaphore to wait for the caching event on the main thread.
    rt::local!(caching_was_triggered, Semaphore);
    Semaphore::ctor(caching_was_triggered, 0);
    let _caching_was_triggered = rt::guard(caching_was_triggered);
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let mut last_time_callback_was_called = TimeTicks::new();
    {
        rt::temp!(t_2, shared_ptr<StreamingDecoder>);
        rt::temp!(t_1, __Cr_function_fn_7a52a);
        *t_2.p() = StreamTester::stream(tester);
        StreamingDecoder::SetMoreFunctionsCanBeSerializedCallback((*t_2.live()).op_arrow(), {
            __Cr_function_fn_7a52a::__Cr_ctor_Lambda_void_Lambda_647_84498(
                t_1.p(),
                RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout_Lambda_1625 {
                    last_time_callback_was_called: &raw mut last_time_callback_was_called,
                    caching_was_triggered,
                },
            );
            t_1.live()
        });
    }
    // This is used when waiting for the semaphore to be signalled. We need to
    // continue running compiler tasks while waiting.
    let WaitForCaching =
        RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout_Lambda_1637 { caching_was_triggered, tester };
    let mut code: [u8; 5] = [
        /* body */ 4,
        /* locals count */ 0 & (1u8 << 7).wrapping_sub(1),
        kExprLocalGet as u8,
        0,
        kExprEnd as u8,
    ];
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout_bytes.p() as *const u8,
        rt::len(RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout_bytes.p()),
    );
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseFulfilled(tester), V8_Fatal, c"tester.IsPromiseFulfilled()");
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let instance: Handle<WasmInstanceObject>;
    {
        // Create an instance.
        rt::local!(thrower, ErrorThrower);
        ErrorThrower::ctor(thrower, i_isolate, c"TestMoreFunctionsCanBeSerializedCallback".as_ptr());
        let _thrower = rt::guard(thrower);
        instance = indirect_handle_Isolate_ptr::<WasmInstanceObject>(
            WasmEngine::SyncInstantiate(
                GetWasmEngine(),
                i_isolate,
                thrower,
                StreamTester::module_object(tester),
                MaybeDirectHandle::<JSReceiver>::new(),
                MaybeDirectHandle::<Map>::new(),
            )
            .ToHandleChecked(),
            i_isolate,
        );
        rt::check!(!ErrorThrower::error(thrower), V8_Fatal, c"!thrower.error()");
        // Execute the first function 100 times (which triggers tier-up and hence
        // caching).
        let func_a = GetExportedFunction(
            i_isolate,
            DirectHandle::<WasmInstanceObject>::internal_new_T_674_f08ef(instance),
            c"a".as_ptr(),
        )
        .ToHandleChecked();
        let receiver = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(crate::src::execution::isolate::Isolate::factory(
                i_isolate,
            ) as *mut FactoryBase<Factory>),
        );
        for _ in 0..100i32 {
            Execution::Call(
                i_isolate,
                DirectHandle::<Object>::new_T_669::<WasmExportedFunction>(func_a),
                receiver,
                base_Vector_d161b::<DirectHandle<Object>>::new(),
            )
            .Check();
        }
    }
    // Ensure that background compilation is being executed.
    StreamTester::RunCompilerTasks(tester);
    // The caching callback should be called within the next second (be generous).
    rt::check!(
        RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout_Lambda_1637::call(
            &raw const WaitForCaching,
            caching_expected_timeout_ms
        ),
        V8_Fatal,
        c"WaitForCaching(caching_expected_timeout_ms)"
    );
    // There should be no other caching happening within the next 20ms.
    rt::check!(
        !RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout_Lambda_1637::call(
            &raw const WaitForCaching,
            no_caching_expected_timeout_ms
        ),
        V8_Fatal,
        c"!WaitForCaching(no_caching_expected_timeout_ms)"
    );
    {
        // Now execute the other two functions 100 times and validate that this
        // triggers another event (but not two).
        let func_b_and_c: [DirectHandle<WasmExportedFunction>; 2] = [
            GetExportedFunction(
                i_isolate,
                DirectHandle::<WasmInstanceObject>::internal_new_T_674_f08ef(instance),
                c"b".as_ptr(),
            )
            .ToHandleChecked(),
            GetExportedFunction(
                i_isolate,
                DirectHandle::<WasmInstanceObject>::internal_new_T_674_f08ef(instance),
                c"c".as_ptr(),
            )
            .ToHandleChecked(),
        ];
        let receiver = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(crate::src::execution::isolate::Isolate::factory(
                i_isolate,
            ) as *mut FactoryBase<Factory>),
        );
        for _ in 0..100i32 {
            for func in rt::values_in(&raw const func_b_and_c) {
                Execution::Call(
                    i_isolate,
                    DirectHandle::<Object>::new_T_669::<WasmExportedFunction>(func),
                    receiver,
                    base_Vector_d161b::<DirectHandle<Object>>::new(),
                )
                .Check();
            }
        }
    }
    // Ensure that background compilation is being executed.
    StreamTester::RunCompilerTasks(tester);
    // The caching callback should be called within the next second (be generous).
    rt::check!(
        RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout_Lambda_1637::call(
            &raw const WaitForCaching,
            caching_expected_timeout_ms
        ),
        V8_Fatal,
        c"WaitForCaching(caching_expected_timeout_ms)"
    );
    // There should be no other caching happening within the next 20ms.
    rt::check!(
        !RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout_Lambda_1637::call(
            &raw const WaitForCaching,
            no_caching_expected_timeout_ms
        ),
        V8_Fatal,
        c"!WaitForCaching(no_caching_expected_timeout_ms)"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test),
    pub TearDown:
        unsafe fn(*mut StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test),
    pub TestBody:
        unsafe fn(*mut StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test_test_info_()
{
    *StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_38f8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1594,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1594,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1594,
            ),
            unique_ptr_38f8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test,
                    >,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test,
                >::internal_new_7dbb2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test_vtable {
    pub destroy:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test),
    pub delete:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test),
    pub SetUp:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test),
    pub TearDown:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test),
    pub TestBody:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test_VTABLE:
    rt::Const<(
        rt::VTable<
            StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test_vtable,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody:
            StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) = &raw const StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test_test_info_()
 {
    *StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test_test_info_
        .start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d44b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1594,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1594,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1594,
            ),
            unique_ptr_d44b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test,
                    >,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test,
                >::internal_new_a0e57());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout_Lambda_1625 {
    pub last_time_callback_was_called: *mut TimeTicks,
    pub caching_was_triggered: *mut Semaphore,
}

impl RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout_Lambda_1625 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut module: shared_ptr<NativeModule>) {
        let _module = rt::guard(&raw mut module);
        let now = TimeTicks::Now();
        let ms_since_last_time =
            TimeDelta::InMilliseconds(&now.base.op_sub_TimeTicks(*(*this).last_time_callback_was_called));
        // The timeout should have been respected.
        let _cmp = CmpLEImpl_i32_isize(10, ms_since_last_time);
        rt::check!(_cmp, V8_Fatal, c"kCachingTimeoutMs <= ms_since_last_time");
        *(*this).last_time_callback_was_called = now;
        Semaphore::Signal((*this).caching_was_triggered);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout_Lambda_1637 {
    pub caching_was_triggered: *mut Semaphore,
    pub tester: *mut StreamTester,
}

impl RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout_Lambda_1637 {
    #[inline]
    pub unsafe fn call(this: *const Self, ms: i32) -> bool {
        let oneMs = TimeDelta { delta_: 1000 };
        for _ in 0..ms {
            if Semaphore::WaitFor((*this).caching_was_triggered, &raw const oneMs) {
                return true;
            }
            StreamTester::RunCompilerTasks((*this).tester);
        }
        false
    }
}

pub static RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout_bytes: rt::Const<[u8; 40]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    6,
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    4,
    3 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    kExportSectionCode as u8,
    13,
    3 & ((1 << 7) - 1),
    1,
    b'a',
    kExternalFunction,
    0 & ((1 << 7) - 1),
    1,
    b'b',
    kExternalFunction,
    1 & ((1 << 7) - 1),
    1,
    b'c',
    kExternalFunction,
    2 & ((1 << 7) - 1),
    kCodeSectionCode as u8,
    ((1 + size_of::<[i8; 5]>() * 3) & ((1 << 7) - 1)) as u8,
    3 & ((1 << 7) - 1),
]);

pub unsafe fn RunStream_TestHardCachingThreshold(platform: *mut MockPlatform, isolate: *mut Isolate) {
    // The "more functions can be serialized" callback will only be triggered with
    // dynamic tiering, so skip this test if dynamic tiering is disabled.
    if !(*v8_flags.p()).wasm_dynamic_tiering.to_bool() {
        return;
    }
    // Reduce the caching threshold to 1 byte and set the hard threshold to 10
    // bytes so that one small function hits both thresholds.
    rt::local!(caching_threshold, FlagScope<i32>);
    FlagScope::<i32>::ctor(caching_threshold, &raw mut (*v8_flags.p()).wasm_caching_threshold, 1);
    let _caching_threshold = rt::guard(caching_threshold);
    rt::local!(caching_hard_threshold, FlagScope<i32>);
    FlagScope::<i32>::ctor(caching_hard_threshold, &raw mut (*v8_flags.p()).wasm_caching_hard_threshold, 10);
    let _caching_hard_threshold = rt::guard(caching_hard_threshold);
    // Set a caching timeout such that the hard threshold has any meaning. This
    // timeout should never be reached.
    let kCachingTimeoutMs: i32 = 1000;
    rt::local!(caching_timeout, FlagScope<i32>);
    FlagScope::<i32>::ctor(caching_timeout, &raw mut (*v8_flags.p()).wasm_caching_timeout_ms, kCachingTimeoutMs);
    let _caching_timeout = rt::guard(caching_timeout);
    // Use a semaphore to wait for the caching event on the main thread.
    let mut caching_was_triggered = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(false);
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    {
        rt::temp!(t_2, shared_ptr<StreamingDecoder>);
        rt::temp!(t_1, __Cr_function_fn_7a52a);
        *t_2.p() = StreamTester::stream(tester);
        StreamingDecoder::SetMoreFunctionsCanBeSerializedCallback((*t_2.live()).op_arrow(), {
            __Cr_function_fn_7a52a::__Cr_ctor_Lambda_void_Lambda_647_e2cf8(
                t_1.p(),
                RunStream_TestHardCachingThreshold_Lambda { caching_was_triggered: &raw mut caching_was_triggered },
            );
            t_1.live()
        });
    }
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestHardCachingThreshold_bytes.p() as *const u8,
        rt::len(RunStream_TestHardCachingThreshold_bytes.p()),
    );
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseFulfilled(tester), V8_Fatal, c"tester.IsPromiseFulfilled()");
    rt::check!(
        !<__Cr___atomic_base_65f19<bool>>::to_bool(&raw const caching_was_triggered.base),
        V8_Fatal,
        c"!caching_was_triggered"
    );
    {
        // Create an instance.
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        rt::local!(thrower, ErrorThrower);
        ErrorThrower::ctor(thrower, i_isolate, c"TestMoreFunctionsCanBeSerializedCallback".as_ptr());
        let _thrower = rt::guard(thrower);
        let instance = WasmEngine::SyncInstantiate(
            GetWasmEngine(),
            i_isolate,
            thrower,
            StreamTester::module_object(tester),
            MaybeDirectHandle::<JSReceiver>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
        .ToHandleChecked();
        rt::check!(!ErrorThrower::error(thrower), V8_Fatal, c"!thrower.error()");
        rt::check!(
            !<__Cr___atomic_base_65f19<bool>>::to_bool(&raw const caching_was_triggered.base),
            V8_Fatal,
            c"!caching_was_triggered"
        );
        // Execute the function 100 times (which triggers tier-up and hence
        // caching).
        let func_a = GetExportedFunction(i_isolate, instance, c"a".as_ptr()).ToHandleChecked();
        let receiver = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(crate::src::execution::isolate::Isolate::factory(
                i_isolate,
            ) as *mut FactoryBase<Factory>),
        );
        for _ in 0..100i32 {
            Execution::Call(
                i_isolate,
                DirectHandle::<Object>::new_T_669::<WasmExportedFunction>(func_a),
                receiver,
                base_Vector_d161b::<DirectHandle<Object>>::new(),
            )
            .Check();
        }
    }
    // Ensure that background compilation is being executed.
    StreamTester::RunCompilerTasks(tester);
    // Caching should have been triggered now.
    rt::check!(
        <__Cr___atomic_base_65f19<bool>>::to_bool(&raw const caching_was_triggered.base),
        V8_Fatal,
        c"caching_was_triggered"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestHardCachingThreshold_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestHardCachingThreshold_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestHardCachingThreshold_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestHardCachingThreshold_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestHardCachingThreshold_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestHardCachingThreshold_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestHardCachingThreshold_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestHardCachingThreshold_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestHardCachingThreshold_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestHardCachingThreshold_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestHardCachingThreshold_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestHardCachingThreshold_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestHardCachingThreshold_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestHardCachingThreshold_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestHardCachingThreshold_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestHardCachingThreshold_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestHardCachingThreshold(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestHardCachingThreshold_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestHardCachingThreshold_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestHardCachingThreshold_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2dc0_22dc0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestHardCachingThreshold".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1734,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1734,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1734,
            ),
            __Cr_unique_ptr_2dc0_22dc0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestHardCachingThreshold_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestHardCachingThreshold_Test,
                >::internal_new_59016());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestHardCachingThreshold_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestHardCachingThreshold(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_369e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestHardCachingThreshold".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1734,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1734,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1734,
            ),
            unique_ptr_369e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test,
                >::internal_new_5cfe3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestHardCachingThreshold_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStream_TestHardCachingThreshold_Lambda {
    pub caching_was_triggered: *mut __Cr_atomic_d82f7<bool>,
}

impl RunStream_TestHardCachingThreshold_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, module: *const shared_ptr<NativeModule>) {
        <__Cr_atomic_d82f7<bool>>::op_assign((*this).caching_was_triggered, true);
    }
}

pub static RunStream_TestHardCachingThreshold_bytes: rt::Const<[u8; 35]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    6,
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    2,
    1 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    kExportSectionCode as u8,
    5,
    1 & ((1 << 7) - 1),
    1,
    b'a',
    kExternalFunction,
    0 & ((1 << 7) - 1),
    kCodeSectionCode as u8,
    6,
    1 & ((1 << 7) - 1),
    4,
    0 & ((1 << 7) - 1),
    kExprLocalGet as u8,
    0,
    kExprEnd as u8,
]);

/// Regression test: if the hard caching threshold is reached while a delayed
/// {TriggerCodeCachingAfterTimeoutTask} is pending, the task finds
/// {bytes_since_last_chunk_} below the threshold and returns early. It must
/// still reset {last_top_tier_compilation_timestamp_}, otherwise no further
/// timeout task is ever posted for subsequent tier-up batches.
pub unsafe fn RunStream_RegressCachingTimeoutStuckAfterHardThreshold(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    // The "more functions can be serialized" callback will only be triggered with
    // dynamic tiering, so skip this test if dynamic tiering is disabled.
    if !(*v8_flags.p()).wasm_dynamic_tiering.to_bool() {
        return;
    }
    // With {single_threaded}, caching is always triggered immediately and no
    // timeout task is involved.
    if (*v8_flags.p()).single_threaded.to_bool() {
        return;
    }
    // The soft threshold is tiny, so that tiering up a single function reaches
    // it. The hard threshold is initially huge and lowered after Step 1 once we
    // know the compiled size of a single function.
    rt::local!(caching_threshold, FlagScope<i32>);
    FlagScope::<i32>::ctor(caching_threshold, &raw mut (*v8_flags.p()).wasm_caching_threshold, 1);
    let _caching_threshold = rt::guard(caching_threshold);
    let kCachingTimeoutMs: i32 = 50;
    rt::local!(caching_timeout, FlagScope<i32>);
    FlagScope::<i32>::ctor(caching_timeout, &raw mut (*v8_flags.p()).wasm_caching_timeout_ms, kCachingTimeoutMs);
    let _caching_timeout = rt::guard(caching_timeout);
    rt::local!(caching_hard_threshold, FlagScope<i32>);
    FlagScope::<i32>::ctor(caching_hard_threshold, &raw mut (*v8_flags.p()).wasm_caching_hard_threshold, 1_000_000);
    let _caching_hard_threshold = rt::guard(caching_hard_threshold);
    rt::local!(caching_was_triggered, Semaphore);
    Semaphore::ctor(caching_was_triggered, 0);
    let _caching_was_triggered = rt::guard(caching_was_triggered);
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    {
        rt::temp!(t_2, shared_ptr<StreamingDecoder>);
        rt::temp!(t_1, __Cr_function_fn_7a52a);
        *t_2.p() = StreamTester::stream(tester);
        StreamingDecoder::SetMoreFunctionsCanBeSerializedCallback((*t_2.live()).op_arrow(), {
            __Cr_function_fn_7a52a::__Cr_ctor_Lambda_void_Lambda_647_e0f86(
                t_1.p(),
                RunStream_RegressCachingTimeoutStuckAfterHardThreshold_Lambda_1834 { caching_was_triggered },
            );
            t_1.live()
        });
    }
    // Wait for up to {ms} milliseconds for a caching event, running compiler
    // tasks in between.
    let WaitForCaching =
        RunStream_RegressCachingTimeoutStuckAfterHardThreshold_Lambda_1840 { caching_was_triggered, tester };
    let mut code: [u8; 5] = [
        /* body */ 4,
        /* locals count */ 0 & (1u8 << 7).wrapping_sub(1),
        kExprLocalGet as u8,
        0,
        kExprEnd as u8,
    ];
    StreamTester::OnBytesReceived(
        tester,
        RunStream_RegressCachingTimeoutStuckAfterHardThreshold_bytes.p() as *const u8,
        rt::len(RunStream_RegressCachingTimeoutStuckAfterHardThreshold_bytes.p()),
    );
    for _ in 0..4i32 {
        StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    }
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseFulfilled(tester), V8_Fatal, c"tester.IsPromiseFulfilled()");
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let instance: Handle<WasmInstanceObject>;
    {
        rt::local!(thrower, ErrorThrower);
        ErrorThrower::ctor(thrower, i_isolate, c"RegressCachingTimeoutStuckAfterHard".as_ptr());
        let _thrower = rt::guard(thrower);
        instance = indirect_handle_Isolate_ptr::<WasmInstanceObject>(
            WasmEngine::SyncInstantiate(
                GetWasmEngine(),
                i_isolate,
                thrower,
                StreamTester::module_object(tester),
                MaybeDirectHandle::<JSReceiver>::new(),
                MaybeDirectHandle::<Map>::new(),
            )
            .ToHandleChecked(),
            i_isolate,
        );
        rt::check!(!ErrorThrower::error(thrower), V8_Fatal, c"!thrower.error()");
    }
    // Step 1: Tier up one function. This passes the soft threshold (but not the
    // hard threshold), hence schedules a delayed caching task and sets
    // {last_top_tier_compilation_timestamp_}.
    TriggerTierUp(
        i_isolate,
        WasmInstanceObject::trusted_data(
            instance.internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(i_isolate),
        ),
        0,
    );
    StreamTester::RunCompilerTasks(tester);
    let one_func_size: usize;
    {
        rt::local!(code_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(code_scope);
        let _code_scope = rt::guard(code_scope);
        let mut module = StreamTester::native_module(tester);
        let _module = rt::guard(&raw mut module);
        rt::check!(
            !NativeModule::GetCode(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module), 0).is_null()
                && !WasmCode::is_liftoff(NativeModule::GetCode(
                    CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module),
                    0
                )),
            V8_Fatal,
            c"module->GetCode(0) != nullptr && !module->GetCode(0)->is_liftoff()"
        );
        one_func_size = WasmCode::instructions(NativeModule::GetCode(
            CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module),
            0,
        ))
        .size();
        let _cmp = CmpLTImpl_i32_usize(0, one_func_size);
        rt::check!(_cmp, V8_Fatal, c"0 < one_func_size");
    }
    // Set the hard threshold to 2x a single function's code size, so that a
    // single function stays below it while two or more functions reach it.
    FlagValue::<i32>::Set_i32(
        &raw mut (*v8_flags.p()).wasm_caching_hard_threshold,
        2usize.wrapping_mul(one_func_size) as i32,
    );
    // Step 2: Before the timeout expires, tier up more functions such that the
    // hard threshold is reached. This triggers caching immediately and resets
    // {bytes_since_last_chunk_}, while the delayed task from Step 1 is still
    // pending.
    TriggerTierUp(
        i_isolate,
        WasmInstanceObject::trusted_data(
            instance.internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(i_isolate),
        ),
        1,
    );
    TriggerTierUp(
        i_isolate,
        WasmInstanceObject::trusted_data(
            instance.internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(i_isolate),
        ),
        2,
    );
    StreamTester::RunCompilerTasks(tester);
    {
        rt::local!(code_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(code_scope);
        let _code_scope_2 = rt::guard(code_scope);
        let mut module = StreamTester::native_module(tester);
        let _module_2 = rt::guard(&raw mut module);
        let mut total: usize = 0;
        for i in 0..3i32 {
            rt::check!(
                !NativeModule::GetCode(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module), i as u32).is_null()
                    && !WasmCode::is_liftoff(NativeModule::GetCode(
                        CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module),
                        i as u32
                    )),
                V8_Fatal,
                c"module->GetCode(i) != nullptr && !module->GetCode(i)->is_liftoff()"
            );
            total = total.wrapping_add(
                WasmCode::instructions(NativeModule::GetCode(
                    CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut module),
                    i as u32,
                ))
                .size(),
            );
        }
        let _cmp = CmpLEImpl_usize_usize((*v8_flags.p()).wasm_caching_hard_threshold.to_i32() as usize, total);
        rt::check!(_cmp, V8_Fatal, c"static_cast<size_t>(v8_flags.wasm_caching_hard_threshold) <= total");
    }
    rt::check!(
        RunStream_RegressCachingTimeoutStuckAfterHardThreshold_Lambda_1840::call(&raw const WaitForCaching, 10_000),
        V8_Fatal,
        c"WaitForCaching(10'000)"
    );
    // Step 3: Wait for the pending delayed task to run. It finds
    // {bytes_since_last_chunk_ == 0} and returns early without triggering
    // another caching event.
    rt::check!(
        !RunStream_RegressCachingTimeoutStuckAfterHardThreshold_Lambda_1840::call(&raw const WaitForCaching, 3 * 50),
        V8_Fatal,
        c"!WaitForCaching(3 * kCachingTimeoutMs)"
    );
    // Step 4: Tier up another function, passing the soft (but not the hard)
    // threshold again. This must schedule a new timeout task and eventually
    // trigger caching.
    TriggerTierUp(
        i_isolate,
        WasmInstanceObject::trusted_data(
            instance.internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(i_isolate),
        ),
        3,
    );
    StreamTester::RunCompilerTasks(tester);
    rt::check!(
        RunStream_RegressCachingTimeoutStuckAfterHardThreshold_Lambda_1840::call(&raw const WaitForCaching, 10_000),
        V8_Fatal,
        c"no caching event after the timeout task returned early"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test_vtable {
        destroy: StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Regression test: if the hard caching threshold is reached while a delayed
        // {TriggerCodeCachingAfterTimeoutTask} is pending, the task finds
        // {bytes_since_last_chunk_} below the threshold and returns early. It must
        // still reset {last_top_tier_compilation_timestamp_}, otherwise no further
        // timeout task is ever posted for subsequent tier-up batches.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Regression test: if the hard caching threshold is reached while a delayed
        // {TriggerCodeCachingAfterTimeoutTask} is pending, the task finds
        // {bytes_since_last_chunk_} below the threshold and returns early. It must
        // still reset {last_top_tier_compilation_timestamp_}, otherwise no further
        // timeout task is ever posted for subsequent tier-up batches.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_RegressCachingTimeoutStuckAfterHardThreshold(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test_test_info_() {
    *StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3f11);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncRegressCachingTimeoutStuckAfterHardThreshold".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1813,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1813,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1813,
            ),
            unique_ptr_3f11::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test,
                >::internal_new_eea83());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncRegressCachingTimeoutStuckAfterHardThreshold_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test_vtable {
    pub destroy:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test),
    pub delete:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test),
    pub TearDown:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test),
    pub TestBody:
        unsafe fn(*mut StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test_VTABLE: rt::Const<
    (rt::VTable<StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // Regression test: if the hard caching threshold is reached while a delayed
        // {TriggerCodeCachingAfterTimeoutTask} is pending, the task finds
        // {bytes_since_last_chunk_} below the threshold and returns early. It must
        // still reset {last_top_tier_compilation_timestamp_}, otherwise no further
        // timeout task is ever posted for subsequent tier-up batches.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Regression test: if the hard caching threshold is reached while a delayed
        // {TriggerCodeCachingAfterTimeoutTask} is pending, the task finds
        // {bytes_since_last_chunk_} below the threshold and returns early. It must
        // still reset {last_top_tier_compilation_timestamp_}, otherwise no further
        // timeout task is ever posted for subsequent tier-up batches.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_RegressCachingTimeoutStuckAfterHardThreshold(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test_test_info_()
 {
    *StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_52c0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1813,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1813,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1813,
            ),
            unique_ptr_52c0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test,
                    >,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test,
                >::internal_new_21f06());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStream_RegressCachingTimeoutStuckAfterHardThreshold_Lambda_1834 {
    pub caching_was_triggered: *mut Semaphore,
}

impl RunStream_RegressCachingTimeoutStuckAfterHardThreshold_Lambda_1834 {
    #[inline]
    pub unsafe fn call(this: *const Self, module: *const shared_ptr<NativeModule>) {
        Semaphore::Signal((*this).caching_was_triggered);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStream_RegressCachingTimeoutStuckAfterHardThreshold_Lambda_1840 {
    pub caching_was_triggered: *mut Semaphore,
    pub tester: *mut StreamTester,
}

impl RunStream_RegressCachingTimeoutStuckAfterHardThreshold_Lambda_1840 {
    #[inline]
    pub unsafe fn call(this: *const Self, ms: i32) -> bool {
        let kOneMs = TimeDelta { delta_: 1000 };
        for _ in 0..ms {
            if Semaphore::WaitFor((*this).caching_was_triggered, &raw const kOneMs) {
                return true;
            }
            StreamTester::RunCompilerTasks((*this).tester);
        }
        false
    }
}

pub static RunStream_RegressCachingTimeoutStuckAfterHardThreshold_bytes: rt::Const<[u8; 45]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    6,
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    5,
    4 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    kExportSectionCode as u8,
    17,
    4 & ((1 << 7) - 1),
    1,
    b'a',
    kExternalFunction,
    0 & ((1 << 7) - 1),
    1,
    b'b',
    kExternalFunction,
    1 & ((1 << 7) - 1),
    1,
    b'c',
    kExternalFunction,
    2 & ((1 << 7) - 1),
    1,
    b'd',
    kExternalFunction,
    3 & ((1 << 7) - 1),
    kCodeSectionCode as u8,
    ((1 + size_of::<[i8; 5]>() * 4) & ((1 << 7) - 1)) as u8,
    4 & ((1 << 7) - 1),
]);

/// Test that a compile error contains the name of the function, even if the name
/// section is not present at the time the error is detected.
pub unsafe fn RunStream_TestCompileErrorFunctionName(platform: *mut MockPlatform, isolate: *mut Isolate) {
    {
        let mut t_1 = rt::room!([bool; 2]);
        *(&raw mut t_1 as *mut bool) = false;
        *(&raw mut t_1 as *mut bool).add(1) = true;
        let range_1 = initializer_list::<bool> { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
        for late_names in rt::values(range_1.begin(), range_1.end()) {
            rt::local!(tester, StreamTester);
            StreamTester::ctor(tester, isolate);
            let _tester = rt::guard(tester);
            StreamTester::OnBytesReceived(
                tester,
                RunStream_TestCompileErrorFunctionName_bytes_module_with_code.p() as *const u8,
                rt::len(RunStream_TestCompileErrorFunctionName_bytes_module_with_code.p()),
            );
            if late_names {
                StreamTester::RunCompilerTasks(tester);
            }
            StreamTester::OnBytesReceived(
                tester,
                RunStream_TestCompileErrorFunctionName_bytes_names.p() as *const u8,
                rt::len(RunStream_TestCompileErrorFunctionName_bytes_names.p()),
            );
            StreamTester::FinishStream(tester);
            StreamTester::RunCompilerTasks(tester);
            rt::check!(StreamTester::IsPromiseRejected(tester), V8_Fatal, c"tester.IsPromiseRejected()");
            let _cmp = CmpEQImpl_const_i8_ptr_string_ref(c"CompileError: WebAssembly.compileStreaming(): Compiling function #0:\"f\" failed: function body must end with \"end\" opcode @+26".as_ptr(), StreamTester::error_message(tester));
            rt::check!(_cmp, V8_Fatal, c"\"CompileError: WebAssembly.compileStreaming(): Compiling function \" \"#0:\\\"f\\\" failed: function body must end with \\\"end\\\" opcode @+26\" == tester.error_message()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that a compile error contains the name of the function, even if the name
        // section is not present at the time the error is detected.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that a compile error contains the name of the function, even if the name
        // section is not present at the time the error is detected.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestCompileErrorFunctionName(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1273);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestCompileErrorFunctionName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1953,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1953,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1953,
            ),
            unique_ptr_1273::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test,
                >::internal_new_40d0f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestCompileErrorFunctionName_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that a compile error contains the name of the function, even if the name
        // section is not present at the time the error is detected.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that a compile error contains the name of the function, even if the name
        // section is not present at the time the error is detected.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestCompileErrorFunctionName(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fc5d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestCompileErrorFunctionName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1953,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1953,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1953,
            ),
            unique_ptr_fc5d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test,
                >::internal_new_9fff8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestCompileErrorFunctionName_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestCompileErrorFunctionName_bytes_module_with_code: rt::Const<[u8; 26]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    2 & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    0,
    kCodeSectionCode as u8,
    4 & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    2,
    0,
    kExprNop as u8,
]);

pub static RunStream_TestCompileErrorFunctionName_bytes_names: rt::Const<[u8; 13]> = rt::Const::new([
    kUnknownSectionCode as u8,
    11 & ((1 << 7) - 1),
    4,
    b'n',
    b'a',
    b'm',
    b'e',
    kFunctionCode,
    4,
    1,
    0,
    1,
    b'f',
]);

pub unsafe fn RunStream_TestSetModuleCodeSection(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let mut code: [u8; 6] = [
        /* functions count */ 1 & (1u8 << 7).wrapping_sub(1),
        /* body size */ 4 & (1u8 << 7).wrapping_sub(1),
        /* locals count */ 0 & (1u8 << 7).wrapping_sub(1),
        kExprLocalGet as u8,
        0,
        /* body */ kExprEnd as u8,
    ];
    StreamTester::OnBytesReceived(
        tester,
        RunStream_TestSetModuleCodeSection_bytes.p() as *const u8,
        rt::len(RunStream_TestSetModuleCodeSection_bytes.p()),
    );
    StreamTester::OnBytesReceived(tester, &raw mut code as *const u8, rt::len(&raw const code));
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    let _cmp = CmpEQImpl_usize(
        (*NativeModule::module(CppGCManaged_Ptr::<NativeModule>::op_arrow(
            &mut rt::scoped(StreamTester::native_module(tester)).0,
        )))
        .code
        .offset(),
        rt::len(RunStream_TestSetModuleCodeSection_bytes.p()),
    );
    rt::check!(_cmp, V8_Fatal, c"tester.native_module()->module()->code.offset() == (sizeof(ArraySizeHelper(bytes)))");
    let _cmp = CmpEQImpl_usize(
        (*NativeModule::module(CppGCManaged_Ptr::<NativeModule>::op_arrow(
            &mut rt::scoped(StreamTester::native_module(tester)).0,
        )))
        .code
        .length(),
        rt::len(&raw const code),
    );
    rt::check!(_cmp, V8_Fatal, c"tester.native_module()->module()->code.length() == (sizeof(ArraySizeHelper(code)))");
    rt::check!(StreamTester::IsPromiseFulfilled(tester), V8_Fatal, c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestSetModuleCodeSection(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_420d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestSetModuleCodeSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2007,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2007,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2007,
            ),
            unique_ptr_420d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test,
                >::internal_new_30fe1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestSetModuleCodeSection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestSetModuleCodeSection(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0d99);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestSetModuleCodeSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2007,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2007,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2007,
            ),
            unique_ptr_0d99::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test,
                >::internal_new_bb028());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestSetModuleCodeSection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_TestSetModuleCodeSection_bytes: rt::Const<[u8; 22]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    1,
    kI32Code,
    1,
    kI32Code,
    kFunctionSectionCode as u8,
    2 & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    0,
    kCodeSectionCode as u8,
    (size_of::<[i8; 6]>() & ((1 << 7) - 1)) as u8,
]);

/// Test that profiler does not crash when module is only partly compiled.
pub unsafe fn RunStream_TestProfilingMidStreaming(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let zone = StreamTester::zone(tester);
    // Build module with one exported (named) function.
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
    {
        let sigs = rt::room!(TestSignatures);
        rt::local!(builder, WasmModuleBuilder);
        WasmModuleBuilder::ctor(builder, zone);
        let _builder = rt::guard(builder);
        let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::v_v());
        WasmFunctionBuilder::EmitCode(
            f,
            initializer_list::<u8> { __begin_: &[kExprEnd as u8] as *const [u8; 1] as *const u8, __size_: 1 },
        );
        WasmModuleBuilder::AddExport(
            builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            f,
        );
        WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
    }
    // Start profiler to force code logging.
    let cpu_profiler = CpuProfiler::New(isolate, kDebugNaming, kLazyLogging);
    {
        rt::temp!(t_1, CpuProfilingOptions);
        CpuProfiler::StartProfiling_CpuProfilingOptions(
            cpu_profiler,
            crate::include::v8_primitive::String_::Empty(isolate),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_1.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_1.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    // Send incomplete wire bytes and start compilation.
    StreamTester::OnBytesReceived(
        tester,
        ZoneBuffer::begin(&raw const buffer),
        rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize,
    );
    StreamTester::RunCompilerTasks(tester);
    // Trigger code logging explicitly like the profiler would do.
    rt::check!(WasmCode::ShouldBeLogged(i_isolate), V8_Fatal, c"WasmCode::ShouldBeLogged(i_isolate)");
    WasmEngine::LogOutstandingCodesForIsolate(GetWasmEngine(), i_isolate);
    rt::check!(StreamTester::IsPromisePending(tester), V8_Fatal, c"tester.IsPromisePending()");
    // Finalize stream, stop profiler and clean up.
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
    rt::check!(StreamTester::IsPromiseFulfilled(tester), V8_Fatal, c"tester.IsPromiseFulfilled()");
    let profile = CpuProfiler::StopProfiling(cpu_profiler, crate::include::v8_primitive::String_::Empty(isolate));
    CpuProfile::Delete(profile);
    CpuProfiler::Dispose(cpu_profiler);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that profiler does not crash when module is only partly compiled.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that profiler does not crash when module is only partly compiled.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestProfilingMidStreaming(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_85ad);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestProfilingMidStreaming".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2041,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2041,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2041,
            ),
            unique_ptr_85ad::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test,
                >::internal_new_7734e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestProfilingMidStreaming_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that profiler does not crash when module is only partly compiled.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that profiler does not crash when module is only partly compiled.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestProfilingMidStreaming(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_53fa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestProfilingMidStreaming".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2041,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2041,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2041,
            ),
            unique_ptr_53fa::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test,
                >::internal_new_e8bbd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestProfilingMidStreaming_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub unsafe fn RunStream_TierDownWithError(platform: *mut MockPlatform, isolate: *mut Isolate) {
    // https://crbug.com/1160031
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let zone = StreamTester::zone(tester);
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
    {
        let sigs = rt::room!(TestSignatures);
        rt::local!(builder, WasmModuleBuilder);
        WasmModuleBuilder::ctor(builder, zone);
        let _builder = rt::guard(builder);
        // Type error at i32.add.
        WasmFunctionBuilder::Emit(WasmModuleBuilder::AddFunction(builder, TestSignatures::v_v()), kExprI32Add);
        WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
    }
    WasmEngine::EnterDebuggingForIsolate(GetWasmEngine(), i_isolate);
    StreamTester::OnBytesReceived(tester, ZoneBuffer::begin(&raw const buffer), ZoneBuffer::size(&raw const buffer));
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTierDownWithError_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTierDownWithError_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTierDownWithError_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTierDownWithError_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTierDownWithError_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTierDownWithError_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTierDownWithError_Test),
    pub Setup:
        unsafe fn(*mut StreamingCompilationTest_AsyncTierDownWithError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTierDownWithError_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTierDownWithError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTierDownWithError_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTierDownWithError_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTierDownWithError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTierDownWithError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTierDownWithError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTierDownWithError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TierDownWithError(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTierDownWithError_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTierDownWithError_Test_test_info_() {
    *StreamingCompilationTest_AsyncTierDownWithError_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_33ec);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTierDownWithError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2081,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2081,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2081,
            ),
            unique_ptr_33ec::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StreamingCompilationTest_AsyncTierDownWithError_Test>>(
                    TestFactoryImpl::<StreamingCompilationTest_AsyncTierDownWithError_Test>::internal_new_c71a4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTierDownWithError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTierDownWithError_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTierDownWithError_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTierDownWithError_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTierDownWithError_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTierDownWithError_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTierDownWithError_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTierDownWithError_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTierDownWithError_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTierDownWithError_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTierDownWithError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTierDownWithError_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTierDownWithError_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTierDownWithError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTierDownWithError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTierDownWithError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTierDownWithError_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TierDownWithError(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTierDownWithError_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTierDownWithError_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTierDownWithError_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2e0e_42e0e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTierDownWithError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2081,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2081,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2081,
            ),
            __Cr_unique_ptr_2e0e_42e0e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTierDownWithError_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTierDownWithError_Test,
                >::internal_new_4e9b0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTierDownWithError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub unsafe fn RunStream_Regress1334651(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(tester, StreamTester);
    StreamTester::ctor(tester, isolate);
    let _tester = rt::guard(tester);
    StreamTester::OnBytesReceived(
        tester,
        RunStream_Regress1334651_bytes.p() as *const u8,
        rt::len(RunStream_Regress1334651_bytes.p()),
    );
    StreamTester::FinishStream(tester);
    StreamTester::RunCompilerTasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncRegress1334651_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncRegress1334651_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncRegress1334651_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncRegress1334651_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncRegress1334651_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncRegress1334651_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncRegress1334651_Test),
    pub Setup:
        unsafe fn(*mut StreamingCompilationTest_AsyncRegress1334651_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncRegress1334651_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncRegress1334651_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncRegress1334651_Test_vtable {
        destroy: StreamingCompilationTest_AsyncRegress1334651_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncRegress1334651_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncRegress1334651_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncRegress1334651_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncRegress1334651_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_Regress1334651(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncRegress1334651_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncRegress1334651_Test_test_info_() {
    *StreamingCompilationTest_AsyncRegress1334651_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1006_f1006);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncRegress1334651".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2103,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2103,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2103,
            ),
            __Cr_unique_ptr_1006_f1006::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StreamingCompilationTest_AsyncRegress1334651_Test>>(
                    TestFactoryImpl::<StreamingCompilationTest_AsyncRegress1334651_Test>::internal_new_ec296(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncRegress1334651_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedRegress1334651_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedRegress1334651_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedRegress1334651_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedRegress1334651_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedRegress1334651_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedRegress1334651_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedRegress1334651_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedRegress1334651_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedRegress1334651_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedRegress1334651_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedRegress1334651_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedRegress1334651_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedRegress1334651_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedRegress1334651_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedRegress1334651_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedRegress1334651_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_Regress1334651(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedRegress1334651_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedRegress1334651_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedRegress1334651_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3c24);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedRegress1334651".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2103,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2103,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2103,
            ),
            unique_ptr_3c24::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedRegress1334651_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedRegress1334651_Test,
                >::internal_new_22e4a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedRegress1334651_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

pub static RunStream_Regress1334651_bytes: rt::Const<[u8; 14]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kCodeSectionCode as u8,
    1,
    0 & ((1 << 7) - 1),
    kUnknownSectionCode as u8,
    1,
    0,
]);

pub unsafe fn RunStream_StreamingErrorCrashKeyReused(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(local_state, RunStream_StreamingErrorCrashKeyReused_State);
    RunStream_StreamingErrorCrashKeyReused_State::ctor(local_state);
    let _local_state = rt::guard(local_state);
    *RunStream_StreamingErrorCrashKeyReused_state.p() = local_state;
    crate::include::v8_initialization::V8::SetCrashKeyCallbacks(
        RunStream_StreamingErrorCrashKeyReused_Lambda_2126::to_fn(
            &RunStream_StreamingErrorCrashKeyReused_Lambda_2126 { _empty: 0 },
        ),
        RunStream_StreamingErrorCrashKeyReused_Lambda_2132::to_fn(
            &RunStream_StreamingErrorCrashKeyReused_Lambda_2132 { _empty: 0 },
        ),
    );
    {
        rt::local!(tester, StreamTester);
        StreamTester::ctor(tester, isolate);
        let _tester = rt::guard(tester);
        StreamTester::OnBytesReceived(
            tester,
            RunStream_StreamingErrorCrashKeyReused_truncated_header_2140.p() as *const u8,
            rt::len(RunStream_StreamingErrorCrashKeyReused_truncated_header_2140.p()),
        );
        StreamTester::FinishStream(tester);
        StreamTester::RunCompilerTasks(tester);
        rt::check!(StreamTester::IsPromiseRejected(tester), V8_Fatal, c"tester.IsPromiseRejected()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, (*local_state).alloc_count);
        rt::check!(_cmp, V8_Fatal, c"1 == local_state.alloc_count");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, (*local_state).set_count);
        rt::check!(_cmp, V8_Fatal, c"1 == local_state.set_count");
        let _cmp = CmpEQImpl_const_i8_ptr_string_ref(
            c"StreamingDecoder failed".as_ptr(),
            &raw const (*local_state).last_value,
        );
        rt::check!(_cmp, V8_Fatal, c"\"StreamingDecoder failed\" == local_state.last_value");
    }
    {
        rt::local!(tester, StreamTester);
        StreamTester::ctor(tester, isolate);
        let _tester_2 = rt::guard(tester);
        StreamTester::OnBytesReceived(
            tester,
            RunStream_StreamingErrorCrashKeyReused_invalid_header.p() as *const u8,
            rt::len(RunStream_StreamingErrorCrashKeyReused_invalid_header.p()),
        );
        StreamTester::FinishStream(tester);
        StreamTester::RunCompilerTasks(tester);
        rt::check!(StreamTester::IsPromiseRejected(tester), V8_Fatal, c"tester.IsPromiseRejected()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, (*local_state).alloc_count);
        rt::check!(_cmp, V8_Fatal, c"1 == local_state.alloc_count");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, (*local_state).set_count);
        rt::check!(_cmp, V8_Fatal, c"2 == local_state.set_count");
        rt::check!(
            <basic_string<i8>>::starts_with(&raw const (*local_state).last_value, c"ModuleDecoder: ".as_ptr()),
            V8_Fatal,
            c"local_state.last_value.starts_with(\"ModuleDecoder: \")"
        );
    }
    // A secondary (e.g. worker) Isolate uses the process-wide callbacks
    // registered via V8::SetCrashKeyCallbacks.
    {
        let mut allocator = unique_ptr_Allocator::new_165(ArrayBuffer_Allocator::NewDefaultAllocator());
        let _allocator = rt::guard(&raw mut allocator);
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = allocator.get();
        let worker_isolate = Isolate::New(create_params);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(worker_isolate));
            let _handle_scope = rt::scoped(HandleScope::new(worker_isolate));
            let worker_context = Context::New(
                worker_isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, worker_context);
            let _context_scope = rt::guard(context_scope);
            rt::local!(tester, StreamTester);
            StreamTester::ctor(tester, worker_isolate);
            let _tester_3 = rt::guard(tester);
            StreamTester::OnBytesReceived(
                tester,
                RunStream_StreamingErrorCrashKeyReused_truncated_header_2178.p() as *const u8,
                rt::len(RunStream_StreamingErrorCrashKeyReused_truncated_header_2178.p()),
            );
            StreamTester::FinishStream(tester);
            StreamTester::RunCompilerTasks(tester);
            rt::check!(StreamTester::IsPromiseRejected(tester), V8_Fatal, c"tester.IsPromiseRejected()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(1, (*local_state).alloc_count);
            rt::check!(_cmp, V8_Fatal, c"1 == local_state.alloc_count");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(3, (*local_state).set_count);
            rt::check!(_cmp, V8_Fatal, c"3 == local_state.set_count");
            let _cmp = CmpEQImpl_const_i8_ptr_string_ref(
                c"StreamingDecoder failed".as_ptr(),
                &raw const (*local_state).last_value,
            );
            rt::check!(_cmp, V8_Fatal, c"\"StreamingDecoder failed\" == local_state.last_value");
        }
        Isolate::Dispose(worker_isolate);
    }
    // Eager baseline compilation failing after OnFinishedStream (via
    // CompilationStateCallback -> DoSync<Fail>() in async mode, or synchronously
    // in OnFinishedStream in single-threaded mode).
    if !FlagValues::wasm_jitless.to_bool() {
        rt::local!(eager_compile, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            eager_compile,
            &raw mut (*v8_flags.p()).wasm_lazy_compilation,
            false,
        );
        let _eager_compile = rt::guard(eager_compile);
        rt::local!(tasks_scope, FlagScope<i32>);
        FlagScope::<i32>::ctor(
            tasks_scope,
            &raw mut (*v8_flags.p()).wasm_num_compilation_tasks,
            if (*v8_flags.p()).single_threaded.to_bool() {
                0
            } else {
                (*v8_flags.p()).wasm_num_compilation_tasks.to_i32()
            },
        );
        let _tasks_scope = rt::guard(tasks_scope);
        rt::local!(tester, StreamTester);
        StreamTester::ctor(tester, isolate);
        let _tester_4 = rt::guard(tester);
        let mut buffer = ZoneBuffer::new(StreamTester::zone(tester), ZoneBuffer::kInitialSize);
        let sigs = rt::room!(TestSignatures);
        rt::local!(builder, WasmModuleBuilder);
        WasmModuleBuilder::ctor(builder, StreamTester::zone(tester));
        let _builder = rt::guard(builder);
        WasmFunctionBuilder::Emit(WasmModuleBuilder::AddFunction(builder, TestSignatures::v_v()), kExprI32Add);
        WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
        StreamTester::OnBytesReceived(
            tester,
            ZoneBuffer::begin(&raw const buffer),
            ZoneBuffer::size(&raw const buffer),
        );
        StreamTester::FinishStream(tester);
        StreamTester::RunCompilerTasks(tester);
        rt::check!(StreamTester::IsPromiseRejected(tester), V8_Fatal, c"tester.IsPromiseRejected()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, (*local_state).alloc_count);
        rt::check!(_cmp, V8_Fatal, c"1 == local_state.alloc_count");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(4, (*local_state).set_count);
        rt::check!(_cmp, V8_Fatal, c"4 == local_state.set_count");
        let expected_reason: *const i8 = if (*v8_flags.p()).wasm_num_compilation_tasks.to_i32() == 0 {
            c"CompilationState failed".as_ptr()
        } else {
            c"CompilationStateCallback failed".as_ptr()
        };
        let _cmp = CmpEQImpl_const_i8_ptr_string_ref(expected_reason, &raw const (*local_state).last_value);
        rt::check!(_cmp, V8_Fatal, c"expected_reason == local_state.last_value");
    }
    crate::include::v8_initialization::V8::SetCrashKeyCallbacks(None, None);
    *RunStream_StreamingErrorCrashKeyReused_state.p() =
        std::ptr::null_mut::<RunStream_StreamingErrorCrashKeyReused_State>();
    rt::check!(!V8::HasCrashKeyCallbacks(), V8_Fatal, c"!i::V8::HasCrashKeyCallbacks()");
    rt::check!(
        !crate::src::execution::isolate::Isolate::HasCrashKeyStringCallbacks(
            isolate as *mut crate::src::execution::isolate::Isolate
        ),
        V8_Fatal,
        c"!reinterpret_cast<i::Isolate*>(isolate)->HasCrashKeyStringCallbacks()"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test_vtable {
        destroy: StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_StreamingErrorCrashKeyReused(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test_test_info_() {
    *StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f183_c6f87adb7d41f183);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncStreamingErrorCrashKeyReused".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2114,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2114,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2114,
            ),
            __Cr_unique_ptr_f183_c6f87adb7d41f183::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test,
                >::internal_new_ece7f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncStreamingErrorCrashKeyReused_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_StreamingErrorCrashKeyReused(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fc74);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedStreamingErrorCrashKeyReused".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2114,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2114,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2114,
            ),
            unique_ptr_fc74::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test,
                >::internal_new_f1203());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedStreamingErrorCrashKeyReused_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStream_StreamingErrorCrashKeyReused_State {
    pub alloc_count: i32,
    pub set_count: i32,
    pub last_value: basic_string<i8>,
}

impl rt::Destroy for RunStream_StreamingErrorCrashKeyReused_State {
    #[inline(always)]
    unsafe fn destroy(this: *mut RunStream_StreamingErrorCrashKeyReused_State) {
        RunStream_StreamingErrorCrashKeyReused_State::dtor(this)
    }
}

impl RunStream_StreamingErrorCrashKeyReused_State {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).alloc_count = 0;
        (*this).set_count = 0;
        <basic_string<i8>>::ctor(&raw mut (*this).last_value);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).last_value); }
}

pub static RunStream_StreamingErrorCrashKeyReused_dummy_key: rt::Global<i32> = rt::Global::new(0);

pub static RunStream_StreamingErrorCrashKeyReused_state: rt::Global<*mut RunStream_StreamingErrorCrashKeyReused_State> =
    rt::Global::new(std::ptr::null_mut::<RunStream_StreamingErrorCrashKeyReused_State>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStream_StreamingErrorCrashKeyReused_Lambda_2126 {
    pub _empty: u8,
}

impl RunStream_StreamingErrorCrashKeyReused_Lambda_2126 {
    #[inline]
    pub unsafe fn __invoke(key: *const i8, size: CrashKeySize) -> *mut rt::c_void {
        Self::call(std::ptr::null::<Self>(), key, size)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const i8, CrashKeySize) -> *mut rt::c_void> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, key: *const i8, size: CrashKeySize) -> *mut rt::c_void {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(key, c"v8-wasm-streaming-error".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(key, \"v8-wasm-streaming-error\")");
        let _cmp = base_CmpEQImpl_T_T_424_100d3(crash_key_size::Size1024, size);
        rt::check!(_cmp, V8_Fatal, c"v8::CrashKeySize::Size1024 == size");
        let p_1 = &raw mut (**RunStream_StreamingErrorCrashKeyReused_state.p()).alloc_count;
        *p_1 = (*p_1).wrapping_add(1);
        RunStream_StreamingErrorCrashKeyReused_dummy_key.p() as *mut rt::c_void
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStream_StreamingErrorCrashKeyReused_Lambda_2132 {
    pub _empty: u8,
}

impl RunStream_StreamingErrorCrashKeyReused_Lambda_2132 {
    #[inline]
    pub unsafe fn __invoke(key: *mut rt::c_void, value: basic_string_view<i8, char_traits_i8>) {
        Self::call(std::ptr::null::<Self>(), key, value);
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut rt::c_void, basic_string_view<i8, char_traits_i8>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, key: *mut rt::c_void, value: basic_string_view<i8, char_traits_i8>) {
        let _cmp =
            base_CmpEQImpl_T_T_424_1ec8d::<i32, rt::c_void>(RunStream_StreamingErrorCrashKeyReused_dummy_key.p(), key);
        rt::check!(_cmp, V8_Fatal, c"&dummy_key == key");
        let p_1 = &raw mut (**RunStream_StreamingErrorCrashKeyReused_state.p()).set_count;
        *p_1 = (*p_1).wrapping_add(1);
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(t_2.p(), value, rt::zeroed!(allocator<i8>));
            let a_3 = t_2.live();
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                &raw mut (**RunStream_StreamingErrorCrashKeyReused_state.p()).last_value,
                a_3,
            );
        }
    }
}

pub static RunStream_StreamingErrorCrashKeyReused_truncated_header_2140: rt::Const<[u8; 4]> =
    rt::Const::new([0, 1, 2, 3]);

pub static RunStream_StreamingErrorCrashKeyReused_invalid_header: rt::Const<[u8; 8]> =
    rt::Const::new([0, 1, 2, 3, 4, 5, 6, 7]);

pub static RunStream_StreamingErrorCrashKeyReused_truncated_header_2178: rt::Const<[u8; 4]> =
    rt::Const::new([0, 1, 2, 3]);

/// Regression test for crbug.com/580857997: finishing a stream (success,
/// decoding/validation failure, baseline compilation failure, or
/// deserialization) must schedule a non-nestable foreground task rather than
/// completing synchronously inside an API interrupt.
pub unsafe fn RunStream_FinishStreamInApiInterruptIsDeferred(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(no_cache, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_cache, &raw mut (*v8_flags.p()).wasm_native_module_cache, false);
    let _no_cache = rt::guard(no_cache);
    rt::local!(zone, Zone);
    Zone::ctor(
        zone,
        crate::src::execution::isolate::Isolate::allocator(isolate as *mut crate::src::execution::isolate::Isolate),
        c"RunStream_FinishStreamInApiInterruptIsDeferred".as_ptr(),
    );
    let _zone = rt::guard(zone);
    let mut valid_bytes = GetValidModuleBytes(zone);
    let mut cached_bytes = GetValidCompiledModuleBytes(isolate, zone, valid_bytes);
    let mut invalid_bytes = GetModuleWithInvalidSection(zone);
    let mut invalid_code_bytes = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
    {
        let sigs = rt::room!(TestSignatures);
        rt::local!(builder, WasmModuleBuilder);
        WasmModuleBuilder::ctor(builder, zone);
        let _builder = rt::guard(builder);
        WasmFunctionBuilder::EmitCode(
            WasmModuleBuilder::AddFunction(builder, TestSignatures::v_v()),
            initializer_list::<u8> {
                __begin_: &[kExprI32Add as u8, kExprEnd as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        WasmModuleBuilder::WriteTo(builder, &raw mut invalid_code_bytes);
    }
    rt::local!(success_tester, StreamTester);
    StreamTester::ctor(success_tester, isolate);
    let _success_tester = rt::guard(success_tester);
    // Pre-compile the functions so FinishStream() is the last finisher.
    StreamTester::OnBytesReceived(
        success_tester,
        ZoneBuffer::begin(&raw const valid_bytes),
        ZoneBuffer::size(&raw const valid_bytes),
    );
    StreamTester::RunCompilerTasks(success_tester);
    rt::check!(StreamTester::IsPromisePending(success_tester), V8_Fatal, c"success_tester.IsPromisePending()");
    rt::local!(compile_error_tester, StreamTester);
    StreamTester::ctor(compile_error_tester, isolate);
    let _compile_error_tester = rt::guard(compile_error_tester);
    {
        // Disable lazy compilation so the invalid function body fails in
        // CompilationState rather than ValidateFunctionsStreamingJob.
        rt::local!(eager_compile, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            eager_compile,
            &raw mut (*v8_flags.p()).wasm_lazy_compilation,
            false,
        );
        let _eager_compile = rt::guard(eager_compile);
        StreamTester::OnBytesReceived(
            compile_error_tester,
            ZoneBuffer::begin(&raw const invalid_code_bytes),
            ZoneBuffer::size(&raw const invalid_code_bytes),
        );
        StreamTester::RunCompilerTasks(compile_error_tester);
        rt::check!(
            StreamTester::IsPromisePending(compile_error_tester),
            V8_Fatal,
            c"compile_error_tester.IsPromisePending()"
        );
    }
    rt::local!(error_tester, StreamTester);
    StreamTester::ctor(error_tester, isolate);
    let _error_tester = rt::guard(error_tester);
    rt::local!(cached_tester, StreamTester);
    StreamTester::ctor(cached_tester, isolate);
    let _cached_tester = rt::guard(cached_tester);
    StreamTester::SetHasCompiledModuleBytes(cached_tester);
    let mut interrupt_compilation = make_unique_WasmModuleCompilation_0(&WasmModuleObject_CompileOptions {
        builtins: WasmModuleObject_CompileOptions_Builtins::kNone as i32,
        imported_string_constants_module: std::ptr::null::<i8>(),
        source_url: basic_string_view::<i8, char_traits_i8>::new(),
    });
    let _interrupt_compilation = rt::guard(&raw mut interrupt_compilation);
    WasmModuleCompilation::SetHasCompiledModuleBytes(interrupt_compilation.op_arrow());
    let mut data = RunStream_FinishStreamInApiInterruptIsDeferred_InterruptData {
        platform,
        valid_bytes: &raw mut valid_bytes,
        cached_bytes: &raw mut cached_bytes,
        invalid_bytes: &raw mut invalid_bytes,
        success_tester,
        compile_error_tester,
        error_tester,
        cached_tester,
        interrupt_compilation: interrupt_compilation.get(),
        interrupt_compilation_resolved: false,
        interrupt_ran: false,
    };
    Isolate::RequestInterrupt(
        isolate,
        RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_2283::to_fn(
            &RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_2283 { _empty: 0 },
        ),
        &raw mut data as *mut rt::c_void,
    );
    StackGuard::HandleInterrupts(
        crate::src::execution::isolate::Isolate::stack_guard(isolate as *mut crate::src::execution::isolate::Isolate),
        stack_guard_interrupt_level::kAnyEffect,
    );
    rt::check!(data.interrupt_ran, V8_Fatal, c"data.interrupt_ran");
    rt::check!(StreamTester::IsPromisePending(success_tester), V8_Fatal, c"success_tester.IsPromisePending()");
    rt::check!(
        StreamTester::IsPromisePending(compile_error_tester),
        V8_Fatal,
        c"compile_error_tester.IsPromisePending()"
    );
    rt::check!(StreamTester::IsPromisePending(error_tester), V8_Fatal, c"error_tester.IsPromisePending()");
    rt::check!(StreamTester::IsPromisePending(cached_tester), V8_Fatal, c"cached_tester.IsPromisePending()");
    rt::check!(!data.interrupt_compilation_resolved, V8_Fatal, c"!data.interrupt_compilation_resolved");
    StreamTester::RunCompilerTasks(success_tester);
    rt::check!(StreamTester::IsPromiseFulfilled(success_tester), V8_Fatal, c"success_tester.IsPromiseFulfilled()");
    rt::check!(
        StreamTester::IsPromiseRejected(compile_error_tester),
        V8_Fatal,
        c"compile_error_tester.IsPromiseRejected()"
    );
    rt::check!(StreamTester::IsPromiseRejected(error_tester), V8_Fatal, c"error_tester.IsPromiseRejected()");
    rt::check!(StreamTester::IsPromiseFulfilled(cached_tester), V8_Fatal, c"cached_tester.IsPromiseFulfilled()");
    rt::check!(data.interrupt_compilation_resolved, V8_Fatal, c"data.interrupt_compilation_resolved");
    // Also verify that StreamTester (like v8::WasmStreaming::Finish) always
    // defers completion and failure to a foreground task even when JavaScript
    // execution is allowed on the Isolate (e.g. inside Blink's
    // ScriptForbiddenScope, which does not set DisallowJavascriptExecutionScope;
    // see crbug.com/590127500).
    rt::local!(normal_success_tester, StreamTester);
    StreamTester::ctor(normal_success_tester, isolate);
    let _normal_success_tester = rt::guard(normal_success_tester);
    StreamTester::OnBytesReceived(
        normal_success_tester,
        ZoneBuffer::begin(&raw const valid_bytes),
        ZoneBuffer::size(&raw const valid_bytes),
    );
    StreamTester::RunCompilerTasks(normal_success_tester);
    rt::check!(
        StreamTester::IsPromisePending(normal_success_tester),
        V8_Fatal,
        c"normal_success_tester.IsPromisePending()"
    );
    rt::local!(normal_compile_error_tester, StreamTester);
    StreamTester::ctor(normal_compile_error_tester, isolate);
    let _normal_compile_error_tester = rt::guard(normal_compile_error_tester);
    {
        rt::local!(eager_compile, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            eager_compile,
            &raw mut (*v8_flags.p()).wasm_lazy_compilation,
            false,
        );
        let _eager_compile_2 = rt::guard(eager_compile);
        StreamTester::OnBytesReceived(
            normal_compile_error_tester,
            ZoneBuffer::begin(&raw const invalid_code_bytes),
            ZoneBuffer::size(&raw const invalid_code_bytes),
        );
        StreamTester::RunCompilerTasks(normal_compile_error_tester);
        rt::check!(
            StreamTester::IsPromisePending(normal_compile_error_tester),
            V8_Fatal,
            c"normal_compile_error_tester.IsPromisePending()"
        );
    }
    rt::local!(normal_error_tester, StreamTester);
    StreamTester::ctor(normal_error_tester, isolate);
    let _normal_error_tester = rt::guard(normal_error_tester);
    StreamTester::OnBytesReceived(
        normal_error_tester,
        ZoneBuffer::begin(&raw const invalid_bytes),
        ZoneBuffer::size(&raw const invalid_bytes),
    );
    rt::local!(normal_cached_tester, StreamTester);
    StreamTester::ctor(normal_cached_tester, isolate);
    let _normal_cached_tester = rt::guard(normal_cached_tester);
    StreamTester::SetHasCompiledModuleBytes(normal_cached_tester);
    StreamTester::OnBytesReceived(
        normal_cached_tester,
        ZoneBuffer::begin(&raw const valid_bytes),
        ZoneBuffer::size(&raw const valid_bytes),
    );
    StreamTester::FinishStream(normal_success_tester);
    rt::check!(
        StreamTester::IsPromisePending(normal_success_tester),
        V8_Fatal,
        c"normal_success_tester.IsPromisePending()"
    );
    StreamTester::FinishStream(normal_compile_error_tester);
    rt::check!(
        StreamTester::IsPromisePending(normal_compile_error_tester),
        V8_Fatal,
        c"normal_compile_error_tester.IsPromisePending()"
    );
    StreamTester::FinishStream(normal_error_tester);
    rt::check!(
        StreamTester::IsPromisePending(normal_error_tester),
        V8_Fatal,
        c"normal_error_tester.IsPromisePending()"
    );
    StreamTester::FinishStreamWithCachedModuleBytes(
        normal_cached_tester,
        VectorOf_ZoneBuffer_ref(&raw mut cached_bytes).to_Vector_const_u8_u8(),
    );
    rt::check!(
        StreamTester::IsPromisePending(normal_cached_tester),
        V8_Fatal,
        c"normal_cached_tester.IsPromisePending()"
    );
    StreamTester::RunCompilerTasks(normal_success_tester);
    rt::check!(
        StreamTester::IsPromiseFulfilled(normal_success_tester),
        V8_Fatal,
        c"normal_success_tester.IsPromiseFulfilled()"
    );
    rt::check!(
        StreamTester::IsPromiseRejected(normal_compile_error_tester),
        V8_Fatal,
        c"normal_compile_error_tester.IsPromiseRejected()"
    );
    rt::check!(
        StreamTester::IsPromiseRejected(normal_error_tester),
        V8_Fatal,
        c"normal_error_tester.IsPromiseRejected()"
    );
    rt::check!(
        StreamTester::IsPromiseFulfilled(normal_cached_tester),
        V8_Fatal,
        c"normal_cached_tester.IsPromiseFulfilled()"
    );
    // Conversely, WasmModuleCompilation::Finish (which finishes cached-module
    // deserialization synchronously by default, see
    // TestDestroyDuringDeserializationFinish below) must still defer when
    // JavaScript execution is disallowed or inside an API interrupt.
    let mut no_js_compilation = make_unique_WasmModuleCompilation_0(&WasmModuleObject_CompileOptions {
        builtins: WasmModuleObject_CompileOptions_Builtins::kNone as i32,
        imported_string_constants_module: std::ptr::null::<i8>(),
        source_url: basic_string_view::<i8, char_traits_i8>::new(),
    });
    let _no_js_compilation = rt::guard(&raw mut no_js_compilation);
    WasmModuleCompilation::SetHasCompiledModuleBytes(no_js_compilation.op_arrow());
    WasmModuleCompilation::OnBytesReceived(
        no_js_compilation.op_arrow(),
        ZoneBuffer::begin(&raw const valid_bytes),
        ZoneBuffer::size(&raw const valid_bytes),
    );
    let mut no_js_resolved = false;
    {
        rt::local!(no_js, Isolate_DisallowJavascriptExecutionScope);
        Isolate_DisallowJavascriptExecutionScope::ctor(
            no_js,
            isolate,
            Isolate_DisallowJavascriptExecutionScope::THROW_ON_FAILURE,
        );
        let _no_js = rt::guard(no_js);
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>);
            rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *mut variant_5f3a>);
            WasmModuleCompilation::Finish(
                no_js_compilation.op_arrow(),
                isolate,
                {
                    __Cr_function_703b7::<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>::__Cr_ctor_Lambda_void_Lambda_647_9f3c9(t_1.p(), RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_2410 { cached_bytes: &raw mut cached_bytes });
                    t_1.live()
                },
                {
                    __Cr_function_703b7::<*const __policy_storage, *mut variant_5f3a>::__Cr_ctor_Lambda_void_Lambda_647_41b3d(t_2.p(), RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_2414 { no_js_resolved: &raw mut no_js_resolved });
                    t_2.live()
                },
            );
        }
        rt::check!(!no_js_resolved, V8_Fatal, c"!no_js_resolved");
    }
    MockPlatform::ExecuteTasks(platform);
    rt::check!(no_js_resolved, V8_Fatal, c"no_js_resolved");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test_vtable {
        destroy: StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Regression test for crbug.com/580857997: finishing a stream (success,
        // decoding/validation failure, baseline compilation failure, or
        // deserialization) must schedule a non-nestable foreground task rather than
        // completing synchronously inside an API interrupt.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Regression test for crbug.com/580857997: finishing a stream (success,
        // decoding/validation failure, baseline compilation failure, or
        // deserialization) must schedule a non-nestable foreground task rather than
        // completing synchronously inside an API interrupt.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_FinishStreamInApiInterruptIsDeferred(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test_test_info_() {
    *StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5479);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncFinishStreamInApiInterruptIsDeferred".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2227,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2227,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2227,
            ),
            unique_ptr_5479::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test,
                >::internal_new_4ab09());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncFinishStreamInApiInterruptIsDeferred_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Regression test for crbug.com/580857997: finishing a stream (success,
        // decoding/validation failure, baseline compilation failure, or
        // deserialization) must schedule a non-nestable foreground task rather than
        // completing synchronously inside an API interrupt.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Regression test for crbug.com/580857997: finishing a stream (success,
        // decoding/validation failure, baseline compilation failure, or
        // deserialization) must schedule a non-nestable foreground task rather than
        // completing synchronously inside an API interrupt.
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_FinishStreamInApiInterruptIsDeferred(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7572);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedFinishStreamInApiInterruptIsDeferred".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2227,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2227,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2227,
            ),
            unique_ptr_7572::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test,
                >::internal_new_f5d53());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedFinishStreamInApiInterruptIsDeferred_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStream_FinishStreamInApiInterruptIsDeferred_InterruptData {
    pub platform: *mut MockPlatform,
    pub valid_bytes: *mut ZoneBuffer,
    pub cached_bytes: *mut ZoneBuffer,
    pub invalid_bytes: *mut ZoneBuffer,
    pub success_tester: *mut StreamTester,
    pub compile_error_tester: *mut StreamTester,
    pub error_tester: *mut StreamTester,
    pub cached_tester: *mut StreamTester,
    pub interrupt_compilation: *mut WasmModuleCompilation,
    pub interrupt_compilation_resolved: bool,
    pub interrupt_ran: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_2283 {
    pub _empty: u8,
}

impl RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_2283 {
    #[inline]
    pub unsafe fn __invoke(isolate: *mut Isolate, raw_data: *mut rt::c_void) {
        Self::call(std::ptr::null::<Self>(), isolate, raw_data);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut Isolate, *mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, raw_data: *mut rt::c_void) {
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        rt::check!(
            crate::src::execution::isolate::Isolate::is_executing_api_interrupt(i_isolate),
            V8_Fatal,
            c"i_isolate->is_executing_api_interrupt()"
        );
        let mut d = raw_data as *mut RunStream_FinishStreamInApiInterruptIsDeferred_InterruptData;
        StreamTester::FinishStream((*d).success_tester);
        rt::check!(
            StreamTester::IsPromisePending((*d).success_tester),
            V8_Fatal,
            c"d->success_tester->IsPromisePending()"
        );
        StreamTester::FinishStream((*d).compile_error_tester);
        rt::check!(
            StreamTester::IsPromisePending((*d).compile_error_tester),
            V8_Fatal,
            c"d->compile_error_tester->IsPromisePending()"
        );
        StreamTester::OnBytesReceived(
            (*d).error_tester,
            ZoneBuffer::begin((*d).invalid_bytes),
            ZoneBuffer::size((*d).invalid_bytes),
        );
        StreamTester::FinishStream((*d).error_tester);
        rt::check!(StreamTester::IsPromisePending((*d).error_tester), V8_Fatal, c"d->error_tester->IsPromisePending()");
        StreamTester::OnBytesReceived(
            (*d).cached_tester,
            ZoneBuffer::begin((*d).valid_bytes),
            ZoneBuffer::size((*d).valid_bytes),
        );
        StreamTester::FinishStreamWithCachedModuleBytes(
            (*d).cached_tester,
            VectorOf_ZoneBuffer_ref((*d).cached_bytes).to_Vector_const_u8_u8(),
        );
        // Aborting after FinishStreamWithCachedModuleBytes must be a no-op even
        // while the FinishCompilation task is still pending.
        StreamingDecoder::Abort(rt::scoped(StreamTester::stream((*d).cached_tester)).0.op_arrow());
        rt::check!(
            StreamTester::IsPromisePending((*d).cached_tester),
            V8_Fatal,
            c"d->cached_tester->IsPromisePending()"
        );
        WasmModuleCompilation::OnBytesReceived(
            (*d).interrupt_compilation,
            ZoneBuffer::begin((*d).valid_bytes),
            ZoneBuffer::size((*d).valid_bytes),
        );
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>);
            rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *mut variant_5f3a>);
            WasmModuleCompilation::Finish(
                (*d).interrupt_compilation,
                isolate,
                {
                    __Cr_function_703b7::<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>::__Cr_ctor_Lambda_void_Lambda_647_a4891(t_1.p(), RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_call_Lambda_2312 { d: &raw mut d });
                    t_1.live()
                },
                {
                    __Cr_function_703b7::<*const __policy_storage, *mut variant_5f3a>::__Cr_ctor_Lambda_void_Lambda_647_2d198(t_2.p(), RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_call_Lambda_2316 { d });
                    t_2.live()
                },
            );
        }
        rt::check!(!(*d).interrupt_compilation_resolved, V8_Fatal, c"!d->interrupt_compilation_resolved");
        // Pumping nestable tasks inside the interrupt must not execute the
        // non-nestable foreground completion tasks.
        MockPlatform::ExecuteNestedTasks((*d).platform);
        rt::check!(
            StreamTester::IsPromisePending((*d).success_tester),
            V8_Fatal,
            c"d->success_tester->IsPromisePending()"
        );
        rt::check!(
            StreamTester::IsPromisePending((*d).compile_error_tester),
            V8_Fatal,
            c"d->compile_error_tester->IsPromisePending()"
        );
        rt::check!(StreamTester::IsPromisePending((*d).error_tester), V8_Fatal, c"d->error_tester->IsPromisePending()");
        rt::check!(
            StreamTester::IsPromisePending((*d).cached_tester),
            V8_Fatal,
            c"d->cached_tester->IsPromisePending()"
        );
        rt::check!(!(*d).interrupt_compilation_resolved, V8_Fatal, c"!d->interrupt_compilation_resolved");
        (*d).interrupt_ran = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_call_Lambda_2312 {
    pub d: *mut *mut RunStream_FinishStreamInApiInterruptIsDeferred_InterruptData,
}

impl RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_call_Lambda_2312 {
    #[inline]
    pub unsafe fn call(this: *const Self, caching_interface: *mut WasmStreaming_ModuleCachingInterface) {
        rt::check!(
            StreamingDecoder_Finish_CachingInterface::SetCachedCompiledModuleBytes(
                caching_interface as *mut StreamingDecoder_Finish_CachingInterface,
                __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_465_db797(VectorOf_ZoneBuffer_ref(
                    (**(*this).d).cached_bytes
                ))
            ),
            V8_Fatal,
            c"caching_interface.SetCachedCompiledModuleBytes( base::VectorOf(*d->cached_bytes))"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_call_Lambda_2316 {
    pub d: *mut RunStream_FinishStreamInApiInterruptIsDeferred_InterruptData,
}

impl RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_call_Lambda_2316 {
    #[inline]
    pub unsafe fn call(this: *const Self, module_or_error: variant_5f3a) {
        rt::check!(
            __Cr_holds_alternative_T_1345_975eb::<Local<crate::include::v8_wasm::WasmModuleObject>, Local<Value>, 0>(
                module_or_error
            ),
            V8_Fatal,
            c"std::holds_alternative<Local<v8::WasmModuleObject>>( module_or_error)"
        );
        (*(*this).d).interrupt_compilation_resolved = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_2410 {
    pub cached_bytes: *mut ZoneBuffer,
}

impl RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_2410 {
    #[inline]
    pub unsafe fn call(this: *const Self, caching_interface: *mut WasmStreaming_ModuleCachingInterface) {
        rt::check!(
            StreamingDecoder_Finish_CachingInterface::SetCachedCompiledModuleBytes(
                caching_interface as *mut StreamingDecoder_Finish_CachingInterface,
                __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_465_db797(VectorOf_ZoneBuffer_ref((*this).cached_bytes))
            ),
            V8_Fatal,
            c"caching_interface.SetCachedCompiledModuleBytes( base::VectorOf(cached_bytes))"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_2414 {
    pub no_js_resolved: *mut bool,
}

impl RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_2414 {
    #[inline]
    pub unsafe fn call(this: *const Self, module_or_error: variant_5f3a) {
        rt::check!(
            __Cr_holds_alternative_T_1345_975eb::<Local<crate::include::v8_wasm::WasmModuleObject>, Local<Value>, 0>(
                module_or_error
            ),
            V8_Fatal,
            c"std::holds_alternative<Local<v8::WasmModuleObject>>( module_or_error)"
        );
        *(*this).no_js_resolved = true;
    }
}

pub unsafe fn RunStream_TestDestroyDuringDeserializationFinish(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::local!(no_cache, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_cache, &raw mut (*v8_flags.p()).wasm_native_module_cache, false);
    let _no_cache = rt::guard(no_cache);
    rt::local!(zone, Zone);
    Zone::ctor(
        zone,
        crate::src::execution::isolate::Isolate::allocator(isolate as *mut crate::src::execution::isolate::Isolate),
        c"RunStream_TestDestroyDuringDeserializationFinish".as_ptr(),
    );
    let _zone = rt::guard(zone);
    let wire_bytes = GetValidModuleBytes(zone);
    let mut module_bytes = GetValidCompiledModuleBytes(isolate, zone, wire_bytes);
    let mut compilation = make_unique_WasmModuleCompilation_0(&WasmModuleObject_CompileOptions {
        builtins: WasmModuleObject_CompileOptions_Builtins::kNone as i32,
        imported_string_constants_module: std::ptr::null::<i8>(),
        source_url: basic_string_view::<i8, char_traits_i8>::new(),
    });
    let _compilation = rt::guard(&raw mut compilation);
    WasmModuleCompilation::SetHasCompiledModuleBytes(compilation.op_arrow());
    WasmModuleCompilation::OnBytesReceived(
        compilation.op_arrow(),
        ZoneBuffer::begin(&raw const wire_bytes),
        ZoneBuffer::size(&raw const wire_bytes),
    );
    let mut resolved = false;
    {
        rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>);
        rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *mut variant_5f3a>);
        WasmModuleCompilation::Finish(
            compilation.op_arrow(),
            isolate,
            {
                __Cr_function_703b7::<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>::__Cr_ctor_Lambda_void_Lambda_647_22d0a(t_1.p(), RunStream_TestDestroyDuringDeserializationFinish_Lambda_2439 { module_bytes: &raw mut module_bytes });
                t_1.live()
            },
            {
                __Cr_function_703b7::<*const __policy_storage, *mut variant_5f3a>::__Cr_ctor_Lambda_void_Lambda_647_4070e(t_2.p(), RunStream_TestDestroyDuringDeserializationFinish_Lambda_2448 { resolved: &raw mut resolved, compilation: &raw mut compilation });
                t_2.live()
            },
        );
    }
    rt::check!(resolved, V8_Fatal, c"resolved");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test_vtable {
        destroy: StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestDestroyDuringDeserializationFinish(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test_test_info_() {
    *StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b50a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncTestDestroyDuringDeserializationFinish".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2426,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2426,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2426,
            ),
            unique_ptr_b50a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test,
                >::internal_new_7385f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_AsyncTestDestroyDuringDeserializationFinish_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test_vtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test),
    pub delete: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test),
    pub SetUp: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test),
    pub TearDown: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test),
    pub TestBody: unsafe fn(*mut StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test),
    pub Setup: unsafe fn(
        *mut StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test_vtable {
        destroy: StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test::dtor,
        delete: |p0| unsafe {
            StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_ctor_b4956(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).memory_balancer.to_bool() {
            return;
        }
        rt::local!(single_threaded_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            single_threaded_scope,
            &raw mut (*v8_flags.p()).single_threaded,
            true,
        );
        let _single_threaded_scope = rt::guard(single_threaded_scope);
        let isolate = <WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        rt::local!(reduced_tiering_budget, FlagScope<i32>);
        FlagScope::<i32>::ctor(reduced_tiering_budget, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1);
        let _reduced_tiering_budget = rt::guard(reduced_tiering_budget);
        RunStream_TestDestroyDuringDeserializationFinish(
            WithMockPlatformMixin_WasmUninitializedTestBase::mock_platform(
                this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            ),
            isolate,
        );
    }
}

pub static StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test_test_info_() {
    *StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1c8c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedTestDestroyDuringDeserializationFinish".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2426,
                );
                t_2.live()
            },
            GetTypeId_7d32(),
            SuiteApiResolver_79f0::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2426,
            ),
            SuiteApiResolver_79f0::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2426,
            ),
            unique_ptr_1c8c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test>,
                >(TestFactoryImpl::<
                    StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test,
                >::internal_new_7bfeb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTest_SingleThreadedTestDestroyDuringDeserializationFinish_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>::v8_dtor_1079a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStream_TestDestroyDuringDeserializationFinish_Lambda_2439 {
    pub module_bytes: *mut ZoneBuffer,
}

impl RunStream_TestDestroyDuringDeserializationFinish_Lambda_2439 {
    #[inline]
    pub unsafe fn call(this: *const Self, caching_interface: *mut WasmStreaming_ModuleCachingInterface) {
        rt::check!(
            StreamingDecoder_Finish_CachingInterface::SetCachedCompiledModuleBytes(
                caching_interface as *mut StreamingDecoder_Finish_CachingInterface,
                __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_465_db797(VectorOf_ZoneBuffer_ref((*this).module_bytes))
            ),
            V8_Fatal,
            c"caching_interface.SetCachedCompiledModuleBytes( base::VectorOf(module_bytes))"
        );
        // Allocate and fill a buffer of sizeof(StreamingDecoder) after
        // {FinishCompile} has dropped {AsyncCompileJob::stream_} and
        // {resolution_callback} has destroyed {compilation}.
        let mut overwrite = make_unique_usize::<u8>(size_of::<StreamingDecoder>());
        let _overwrite = rt::guard(&raw mut overwrite);
        rt::memset_inline(overwrite.get() as *mut rt::c_void, 0xaai32, size_of::<StreamingDecoder>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStream_TestDestroyDuringDeserializationFinish_Lambda_2448 {
    pub resolved: *mut bool,
    pub compilation: *mut unique_ptr_WasmModuleCompilation,
}

impl RunStream_TestDestroyDuringDeserializationFinish_Lambda_2448 {
    #[inline]
    pub unsafe fn call(this: *const Self, module_or_error: variant_5f3a) {
        rt::check!(
            __Cr_holds_alternative_T_1345_975eb::<Local<crate::include::v8_wasm::WasmModuleObject>, Local<Value>, 0>(
                module_or_error
            ),
            V8_Fatal,
            c"std::holds_alternative<Local<v8::WasmModuleObject>>( module_or_error)"
        );
        *(*this).resolved = true;
        unique_ptr_WasmModuleCompilation::reset_WasmModuleCompilation_ptr(
            (*this).compilation,
            std::ptr::null_mut::<WasmModuleCompilation>(),
        );
    }
}
