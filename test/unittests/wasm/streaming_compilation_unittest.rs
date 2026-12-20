// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/streaming-compilation-unittest.cc

use crate::imports::strcmp;
use crate::include::{v8_initialization, v8_primitive};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_callbacks::CrashKeySize;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_isolate::{CreateParams, DisallowJavascriptExecutionScope, Isolate, IsolateScope, OnFailure};
use crate::include::v8_local_handle::{HandleScope, MaybeLocal};
use crate::include::v8_maybe::Destroy;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTask, JobHandle, JobTask, PageAllocator, Platform,
    ScopedBlockingCall, ScopedBoostablePriority, Task, TaskPriority, TaskRunner, ThreadIsolatedAllocator,
    TracingController,
};
use crate::include::v8_profiler::{
    CpuProfile, CpuProfileSource, CpuProfiler, CpuProfilingLoggingMode, CpuProfilingMode, CpuProfilingNamingMode,
    CpuProfilingOptions, DiscardedSamplesDelegate,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{
    CompileOptionsBuiltins, ModuleCachingInterface, WasmModuleCompilation, WasmModuleObjectCompileOptions,
};
use crate::lib::atomic::{AtomicBool, __atomic_base, __cxx_atomic_base_impl};
use crate::lib::compare::{CmpUnspecifiedParam, gt_strong_ordering_2};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::hash_table::{__hash_const_iterator, __hash_node, ne_hash_const_iterator};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::list::{__list_const_iterator, __list_iterator, list, ne};
use crate::lib::memory::{
    Construct_2, Delete, NewWithIsolateAndState, NewWithTask, UniquePtrArray_2,
    UniquePtrStreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest,
    UniquePtrStreamingCompilationTestAsyncRegress1334651Test,
    UniquePtrStreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest,
    UniquePtrStreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest,
    UniquePtrStreamingCompilationTestAsyncTestAbortAfterCodeSection1Test,
    UniquePtrStreamingCompilationTestAsyncTestAbortAfterCodeSection2Test,
    UniquePtrStreamingCompilationTestAsyncTestAbortAfterCompilationError1Test,
    UniquePtrStreamingCompilationTestAsyncTestAbortAfterCompilationError2Test,
    UniquePtrStreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test,
    UniquePtrStreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test,
    UniquePtrStreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test,
    UniquePtrStreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test,
    UniquePtrStreamingCompilationTestAsyncTestAbortAfterSectionTest,
    UniquePtrStreamingCompilationTestAsyncTestAbortImmediatelyTest,
    UniquePtrStreamingCompilationTestAsyncTestAbortWithinSection1Test,
    UniquePtrStreamingCompilationTestAsyncTestAbortWithinSection2Test,
    UniquePtrStreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest,
    UniquePtrStreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest,
    UniquePtrStreamingCompilationTestAsyncTestCompileErrorFunctionNameTest,
    UniquePtrStreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest,
    UniquePtrStreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest,
    UniquePtrStreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest,
    UniquePtrStreamingCompilationTestAsyncTestDeserializationFailsTest,
    UniquePtrStreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest,
    UniquePtrStreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest,
    UniquePtrStreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest,
    UniquePtrStreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest,
    UniquePtrStreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest,
    UniquePtrStreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest,
    UniquePtrStreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest,
    UniquePtrStreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest,
    UniquePtrStreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest,
    UniquePtrStreamingCompilationTestAsyncTestErrorInSectionWithCutsTest,
    UniquePtrStreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest,
    UniquePtrStreamingCompilationTestAsyncTestHardCachingThresholdTest,
    UniquePtrStreamingCompilationTestAsyncTestIncrementalCachingTest,
    UniquePtrStreamingCompilationTestAsyncTestModuleWithDataSectionTest,
    UniquePtrStreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest,
    UniquePtrStreamingCompilationTestAsyncTestModuleWithImportedFunctionTest,
    UniquePtrStreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest,
    UniquePtrStreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest,
    UniquePtrStreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest,
    UniquePtrStreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest,
    UniquePtrStreamingCompilationTestAsyncTestOnlyModuleHeaderTest,
    UniquePtrStreamingCompilationTestAsyncTestProfilingMidStreamingTest,
    UniquePtrStreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest,
    UniquePtrStreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest,
    UniquePtrStreamingCompilationTestAsyncTestSetModuleCodeSectionTest,
    UniquePtrStreamingCompilationTestAsyncTierDownWithErrorTest,
    UniquePtrStreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest,
    UniquePtrStreamingCompilationTestSingleThreadedRegress1334651Test,
    UniquePtrStreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest,
    UniquePtrStreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test,
    UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test,
    UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test,
    UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test,
    UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test,
    UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test,
    UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test,
    UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test,
    UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterSectionTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestAbortImmediatelyTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestAbortWithinSection1Test,
    UniquePtrStreamingCompilationTestSingleThreadedTestAbortWithinSection2Test,
    UniquePtrStreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestDeserializationFailsTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestHardCachingThresholdTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestIncrementalCachingTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest,
    UniquePtrStreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest,
    UniquePtrStreamingCompilationTestSingleThreadedTierDownWithErrorTest, allocator, default_delete, make_shared_2,
    make_shared_3, make_unique, make_unique_6, make_unique_with_args_move_3, make_unique_with_n, shared_ptr,
    unique_ptr,
};
use crate::lib::queue::QueueTask;
use crate::lib::source_location::source_location;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::type_traits::{CallWithArgs, CallWithModule};
use crate::lib::unordered_set::UnorderedSetMockJobHandle_2;
use crate::lib::utility::{PairTask, PairWasmCodeVector};
use crate::lib::variant::{VariantWasmModuleObject, holds_alternative};
use crate::lib::vector::{VectorWasmExportedFunction, vector};
use crate::src::base::logging::{
    check, check_eq, check_le, check_lt_3, check_lt_4, check_not_null, check_with_msg, cmp_eq_impl_ptr_ptr_2,
    cmp_ge_impl_lhs, cmp_ne_impl_usize, unreachable, v8_fatal,
};
use crate::src::base::macros::arraysize;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::vector::{ConstVector, Vector, vector_of, vector_of_ref};
use crate::src::builtins::copies::src::base::logging::cmp_le_impl;
use crate::src::codegen::machine_type::MachineType;
use crate::src::copies::base::logging::cmp_eq_impl_u32;
use crate::src::execution::isolate;
use crate::src::execution::execution::Execution;
use crate::src::execution::stack_guard::{InterruptLevel, StackGuard};
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, indirect_handle_with_isolate};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::new_default_job_handle;
use crate::src::objects::casting::cast;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{TaggedObject, TaggedSmi};
use crate::src::objects::union::JSAny;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::print_f;
use crate::src::wasm::module_compiler::trigger_tier_up;
use crate::src::wasm::module_decoder::decode_wasm_module;
use crate::src::wasm::streaming_decoder::{CachingInterface, StreamingDecoder};
use crate::src::wasm::value_type::WASM_VOID;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::{
    CODE_SECTION_CODE, DATA_SECTION_CODE, EXPORT_SECTION_CODE, EXTERNAL_FUNCTION, FUNCTION_SECTION_CODE, I32_CODE,
    NameSectionKindCode, TYPE_SECTION_CODE, UNKNOWN_SECTION_CODE, WASM_FUNCTION_TYPE_CODE, WASM_MAGIC, WASM_VERSION,
};
use crate::src::wasm::wasm_engine::{CompilationResultResolver, WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::{WasmFunction, WasmModule};
use crate::src::wasm::wasm_module_builder::{ImportEncoding, WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::{WasmExportedFunction, WasmInstanceObject, WasmModuleObject};
use crate::src::wasm::wasm_opcodes::{EXPR_END, EXPR_I32_ADD, EXPR_I32_CONST, EXPR_I64_CONST, EXPR_LOCAL_GET, EXPR_NOP};
use crate::src::wasm::wasm_result::{ErrorThrower, Result};
use crate::src::wasm::wasm_serialization::WasmSerializer;
use crate::src::wasm::wasm_tier::ExecutionTier;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::{load_store_opcode_of, u32v_1_2, u32v_1_4};
use crate::test_::common::wasm::wasm_module_runner::get_exported_function;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_str;
use crate::test_::unittests::copies::lib::algorithm::all_of_wasm_code;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_390_VALUE, SOURCE_LOCATION_IMPL_475_VALUE, SOURCE_LOCATION_IMPL_608_VALUE,
};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_crash_key_size;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin;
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
    pub no_stress_concurrent_allocation: FlagScope<bool>,
    pub task_runner: shared_ptr<MockPlatformMockTaskRunner>,
    pub job_handles: UnorderedSetMockJobHandle_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatformMockTaskRunner {
    pub base: TaskRunner,
    pub tasks_lock: Mutex,
    /// We do not execute tasks concurrently, so we only need one list of tasks.
    pub tasks: QueueTask,
    pub non_nestable_tasks: QueueTask,
    pub delayed_tasks: list<PairTask, allocator<PairTask>>,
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
        let _lock_scope = rt::scoped(MutexGuard::new(&raw mut (*this).tasks_lock));
        QueueTask::push(&raw mut (*this).non_nestable_tasks, &raw mut task);
    }

    #[inline]
    pub unsafe fn post_delayed_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        let _lock_scope = rt::scoped(MutexGuard::new(&raw mut (*this).tasks_lock));
        list::<PairTask, allocator<PairTask>>::emplace_back_task(
            &raw mut (*this).delayed_tasks,
            &raw mut task,
            &mut TimeTicks::now().base.add(TimeDelta::from_seconds_d(delay_in_seconds)),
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
        TaskRunner::post_delayed_task(
            this as *mut TaskRunner,
            unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
            delay_in_seconds,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_390_VALUE.p() }),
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

    /// The test must call this repeatedly if delayed tasks were posted, until
    /// all such tasks have been executed.
    #[inline]
    pub unsafe fn execute_tasks(this: *mut Self) {
        Self::execute_tasks_impl(this, /* include_non_nestable */ true);
    }

    #[inline]
    pub unsafe fn execute_nested_tasks(this: *mut Self) {
        Self::execute_tasks_impl(this, /* include_non_nestable */ false);
    }

    #[inline]
    pub unsafe fn execute_tasks_impl(this: *mut Self, include_non_nestable: bool) {
        rt::scoped!(QueueTask, tasks = QueueTask::new());
        loop {
            {
                let _lock_scope = rt::scoped(MutexGuard::new(&raw mut (*this).tasks_lock));
                QueueTask::swap(&raw mut tasks, &raw mut (*this).tasks);
                if include_non_nestable {
                    while !QueueTask::empty(&raw const (*this).non_nestable_tasks) {
                        QueueTask::push(&raw mut tasks, QueueTask::front::<64>(&raw mut (*this).non_nestable_tasks));
                        QueueTask::pop(&raw mut (*this).non_nestable_tasks);
                    }
                }
                // Move all delayed tasks which are ready for execution to {tasks}.
                let now = TimeTicks::now();
                let mut it = list::<PairTask, allocator<PairTask>>::begin_mut(&raw mut (*this).delayed_tasks);
                let end = list::<PairTask, allocator<PairTask>>::end_mut(&raw mut (*this).delayed_tasks);
                while ne::<PairTask>(it, end) {
                    if gt_strong_ordering_2((*it.arrow()).second.base.cmp(now.base), CmpUnspecifiedParam { _empty: 0 })
                    {
                        __list_iterator::<PairTask>::inc(&raw mut it);
                        continue;
                    }
                    QueueTask::push(&raw mut tasks, &raw mut (*it.arrow()).first);
                    it = list::<PairTask, allocator<PairTask>>::erase_2(
                        &raw mut (*this).delayed_tasks,
                        __list_const_iterator::<PairTask>::from___list_iterator(it),
                    );
                }
            }
            // Stop if there are no tasks to execute. Otherwise execute the tasks,
            // then check again.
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
            UnorderedSetMockJobHandle_2::erase_k(&raw mut (*(*this).platform).job_handles, &{ this });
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
    pub unsafe fn is_active(this: *mut Self) -> bool { JobHandle::is_active((*this).orig_handle.arrow()) }

    #[inline]
    pub unsafe fn is_valid(this: *mut Self) -> bool { JobHandle::is_valid((*this).orig_handle.arrow()) }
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
            &raw mut (*this).no_stress_concurrent_allocation,
            &raw mut (*V8_FLAGS.p()).stress_concurrent_allocation,
            false,
        );
        (*this).task_runner = make_shared_2::<MockPlatformMockTaskRunner>();
        (*this).job_handles = UnorderedSetMockJobHandle_2::new();
        check_not_null!((*this).default_platform, c"(default_platform_) != nullptr");
        V8::set_platform_for_testing(this as *mut Platform);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        let mut begin = UnorderedSetMockJobHandle_2::begin_mut(&raw mut (*this).job_handles);
        let end = UnorderedSetMockJobHandle_2::end_mut(&raw mut (*this).job_handles);
        while ne_hash_const_iterator::<*mut MockPlatformMockJobHandle, *mut MockPlatformMockJobHandle>(begin, end) {
            let job_handle = *begin.deref();
            MockPlatformMockJobHandle::reset_platform(job_handle);
            __hash_const_iterator::<*mut __hash_node<*mut MockPlatformMockJobHandle, *mut MockPlatformMockJobHandle>>::inc(&raw mut begin);
        }
        if V8::get_current_platform() == this as *mut Platform {
            V8::set_platform_for_testing((*this).default_platform);
        }
        UnorderedSetMockJobHandle_2::destroy(&raw mut (*this).job_handles);
        <shared_ptr<MockPlatformMockTaskRunner>>::destroy(&raw mut (*this).task_runner);
        FlagScope::<bool>::destroy(&raw mut (*this).no_stress_concurrent_allocation);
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
        UnorderedSetMockJobHandle_2::insert(&raw mut (*this).job_handles, &mut job_handle.get());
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
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_608_VALUE.p() }),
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
        TaskRunner::post_delayed_task(
            (*this).task_runner.arrow() as *mut TaskRunner,
            unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
            delay_in_seconds,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_475_VALUE.p() }),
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

    #[inline]
    pub unsafe fn execute_nested_tasks(this: *mut Self) {
        MockPlatformMockTaskRunner::execute_nested_tasks((*this).task_runner.arrow());
    }
}

impl MockPlatformMockTaskRunner {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut TaskRunner) = TaskRunner::new();
        (*this).base.vptr = rt::table!(MOCK_PLATFORM_MOCK_TASK_RUNNER_VTABLE);
        Mutex::construct(&raw mut (*this).tasks_lock);
        (*this).tasks = QueueTask::new();
        (*this).non_nestable_tasks = QueueTask::new();
        list::<PairTask, allocator<PairTask>>::construct(&raw mut (*this).delayed_tasks);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        list::<PairTask, allocator<PairTask>>::destroy_2(&raw mut (*this).delayed_tasks);
        QueueTask::destroy(&raw mut (*this).non_nestable_tasks);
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
pub enum CompilationState {
    Pending,
    Finished,
    Failed,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResolver {
    pub base: CompilationResultResolver,
    pub isolate: *mut isolate::Isolate,
    pub state: *mut CompilationState,
    pub error_message: *mut string,
    pub module_object: *mut Handle<WasmModuleObject>,
}

impl TestResolver {
    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) { ((**(this as *const *const TestResolverVtable)).destroy)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CompilationResultResolver::destroy(this as *mut CompilationResultResolver);
    }
}

rt::forward!(TestResolver as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::dyn_destroy);

impl TestResolver {
    #[inline]
    pub unsafe fn new(
        isolate: *mut isolate::Isolate,
        state: *mut CompilationState,
        error_message: *mut string,
        module_object: *mut Handle<WasmModuleObject>,
    ) -> Self {
        let mut this = Self { base: CompilationResultResolver::new(), isolate, state, error_message, module_object };
        this.base.vptr = rt::table!(TEST_RESOLVER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn on_compilation_succeeded(this: *mut Self, module: DirectHandle<WasmModuleObject>) {
        *(*this).state = CompilationState::Finished;
        *(*this).module_object = GlobalHandles::create::<WasmModuleObject>(
            isolate::Isolate::global_handles((*this).isolate),
            module.deref(),
        );
    }

    #[inline]
    pub unsafe fn on_compilation_failed(this: *mut Self, error_reason: DirectHandle<JSAny>) {
        *(*this).state = CompilationState::Failed;
        let str_ = Object::to_string_js_any_direct_handle((*this).isolate, error_reason).to_handle_checked();
        string::assign_str(
            (*this).error_message,
            rt::scoped(String::to_c_string(str_.arrow().arrow().arrow(), std::ptr::null_mut::<usize>())).0.get(),
        );
        // Print the error message, for easier debugging on tests that unexpectedly
        // fail compilation.
        print_f(c"Compilation failed: %s\n".as_ptr(), rt::va!(string::c_str((*this).error_message)));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResolverVtable {
    pub on_compilation_succeeded: unsafe fn(*mut TestResolver, usize),
    pub on_compilation_failed: unsafe fn(*mut TestResolver, usize),
    pub destroy: unsafe fn(*mut TestResolver),
    pub delete: unsafe fn(*mut TestResolver),
}

pub static TEST_RESOLVER_VTABLE: rt::Const<(rt::VTable<TestResolverVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestResolverVtable {
        on_compilation_succeeded: |p0, p1| unsafe { TestResolver::on_compilation_succeeded(p0, rt::same_bytes(p1)) },
        on_compilation_failed: |p0, p1| unsafe { TestResolver::on_compilation_failed(p0, rt::same_bytes(p1)) },
        destroy: TestResolver::destroy,
        delete: |p0| unsafe {
            TestResolver::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

rt::forward!(TestResolver as NewWithIsolateAndState<*mut isolate::Isolate, *mut CompilationState, *mut string, *mut Handle<WasmModuleObject>>: new(isolate: *mut isolate::Isolate, state: *mut CompilationState, error_message: *mut string, module_object: *mut Handle<WasmModuleObject>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamTester {
    pub allocator: AccountingAllocator,
    pub zone: Zone,
    pub state: CompilationState,
    pub error_message: string,
    /// This is always a global handle.
    pub module_object: Handle<WasmModuleObject>,
    pub stream: shared_ptr<StreamingDecoder>,
}

impl StreamTester {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<StreamingDecoder>>::destroy(&raw mut (*this).stream);
        string::destroy(&raw mut (*this).error_message);
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"StreamTester".as_ptr());
        (*this).state = CompilationState::Pending;
        (*this).error_message = string::new();
        (*this).module_object = Handle::<WasmModuleObject>::new();
        (*this).stream = <shared_ptr<StreamingDecoder>>::new();
        let i_isolate = isolate as *mut isolate::Isolate;
        let features = WasmEnabledFeatures::from_isolate(i_isolate);
        <shared_ptr<StreamingDecoder>>::assign_move(
            &raw mut (*this).stream,
            &mut rt::scoped(WasmEngine::start_streaming_compilation(
                get_wasm_engine(),
                features,
                &mut rt::scoped(CompileTimeImports::new()).0,
                c"WebAssembly.compileStreaming()".as_ptr(),
                <shared_ptr<CompilationResultResolver>>::from_shared_ptr::<TestResolver>(
                    &mut rt::scoped(make_shared_3::<
                        *mut isolate::Isolate,
                        *mut CompilationState,
                        *mut string,
                        *mut Handle<WasmModuleObject>,
                        TestResolver,
                        *mut isolate::Isolate,
                        *mut CompilationState,
                        *mut string,
                        *mut Handle<WasmModuleObject>,
                    >(
                        i_isolate,
                        &raw mut (*this).state,
                        &raw mut (*this).error_message,
                        &raw mut (*this).module_object,
                    ))
                    .0,
                ),
            ))
            .0,
        );
        StreamingDecoder::initialize_isolate_specific_info((*this).stream.arrow(), i_isolate);
    }

    #[inline]
    pub unsafe fn stream(this: *const Self) -> shared_ptr<StreamingDecoder> {
        <shared_ptr<StreamingDecoder>>::new_copy((*this).stream)
    }

    /// Compiled module object, valid after successful compile.
    #[inline]
    pub unsafe fn module_object(this: *const Self) -> DirectHandle<WasmModuleObject> {
        check!(!(*this).module_object.base.is_null(), c"!module_object_.is_null()");
        DirectHandle::from_handle((*this).module_object)
    }

    /// Compiled native module, valid after successful compile.
    #[inline]
    pub unsafe fn native_module(this: *const Self) -> CppGCManagedPtr<NativeModule> {
        WasmModuleObject::native_module(Self::module_object(this).arrow().arrow().arrow())
    }

    /// Run all compiler tasks, both foreground and background tasks.
    #[inline]
    pub unsafe fn run_compiler_tasks(this: *mut Self) {
        MockPlatform::execute_tasks(V8::get_current_platform() as *mut MockPlatform);
    }

    #[inline]
    pub unsafe fn is_promise_fulfilled(this: *mut Self) -> bool { matches!((*this).state, CompilationState::Finished) }

    #[inline]
    pub unsafe fn is_promise_rejected(this: *mut Self) -> bool { matches!((*this).state, CompilationState::Failed) }

    #[inline]
    pub unsafe fn is_promise_pending(this: *mut Self) -> bool { matches!((*this).state, CompilationState::Pending) }

    #[inline]
    pub unsafe fn on_bytes_received(this: *mut Self, start: *const u8, length: usize) {
        StreamingDecoder::on_bytes_received((*this).stream.arrow(), ConstVector::<u8>::with_data(start, length));
    }

    #[inline]
    pub unsafe fn finish_stream(this: *mut Self) {
        StreamingDecoder::finish(
            (*this).stream.arrow(),
            &mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0,
            false,
        );
    }

    #[inline]
    pub unsafe fn finish_stream_with_cached_module_bytes(this: *mut Self, cached_bytes: ConstVector<u8>) {
        {
            rt::temp!(t, function<*const __policy_storage, *mut ModuleCachingInterface>);
            StreamingDecoder::finish(
                (*this).stream.arrow(),
                {
                    function::<*const __policy_storage, *mut ModuleCachingInterface>::construct::<
                        FinishStreamWithCachedModuleBytesClosure,
                    >(t.p(), FinishStreamWithCachedModuleBytesClosure { cached_bytes });
                    t.live()
                },
                false,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinishStreamWithCachedModuleBytesClosure {
    pub cached_bytes: ConstVector<u8>,
}

impl FinishStreamWithCachedModuleBytesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, caching_interface: *mut ModuleCachingInterface) {
        CachingInterface::set_cached_compiled_module_bytes(
            caching_interface as *mut CachingInterface,
            span::<u8, *const u8>::from_r_2((*this).cached_bytes),
        );
    }
}

impl StreamTester {
    #[inline]
    pub unsafe fn set_has_compiled_module_bytes(this: *mut Self) {
        StreamingDecoder::set_has_compiled_module_bytes((*this).stream.arrow());
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone }

    #[inline]
    pub unsafe fn error_message(this: *const Self) -> *const string { &raw const (*this).error_message }
}

impl rt::Destroy for StreamTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut StreamTester) { StreamTester::destroy(this) }
}

rt::forward!(FinishStreamWithCachedModuleBytesClosure as CallWithArgs<*mut ModuleCachingInterface, ()>: call(this: *const Self, caching_interface: *mut ModuleCachingInterface) = Self::call);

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

pub static EXPORT_NAMES: rt::Const<[*const i8; 3]> = rt::Const::new([c"a".as_ptr(), c"b".as_ptr(), c"c".as_ptr()]);

/// Create a valid module with 3 functions.
pub unsafe fn get_valid_module_bytes(zone: *mut Zone) -> ZoneBuffer {
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    let sigs = rt::room!(TestSignatures);
    rt::object!(builder = WasmModuleBuilder::construct(zone));
    let mut i: u8 = 0;
    for export_name in rt::values_in(EXPORT_NAMES.p()) {
        let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_iii());
        WasmFunctionBuilder::emit_code(f, initializer_list::of(&[EXPR_LOCAL_GET as u8, i, EXPR_END as u8]));
        i = i.wrapping_add(1);
        let _cmp = cmp_ge_impl_lhs::<i32, u8>(3, i);
        rt::check!(_cmp, v8_fatal, c"3 >= ++i");
        WasmModuleBuilder::add_export(builder, string_view::from_s(export_name), f);
    }
    WasmModuleBuilder::write_to(builder, &raw mut buffer);
    buffer
}

/// Create the same valid module as above and serialize it to test streaming
/// with compiled module caching.
pub unsafe fn get_valid_compiled_module_bytes(
    isolate: *mut Isolate,
    zone: *mut Zone,
    wire_bytes: ZoneBuffer,
) -> ZoneBuffer {
    // Use a tester to compile to a NativeModule.
    rt::object!(tester = StreamTester::construct(isolate));
    StreamTester::on_bytes_received(
        tester,
        ZoneBuffer::begin(&raw const wire_bytes),
        ZoneBuffer::size(&raw const wire_bytes),
    );
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_fulfilled(tester), c"tester.IsPromiseFulfilled()");
    rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = StreamTester::native_module(tester));
    rt::check!(
        !CppGCManagedPtr::<NativeModule>::eq(&raw const native_module, std::ptr::null_mut::<rt::c_void>()),
        v8_fatal,
        c"(native_module) != nullptr"
    );
    let i_isolate = isolate as *mut isolate::Isolate;
    rt::scoped!(VectorWasmExportedFunction, exported_functions = VectorWasmExportedFunction::new());
    {
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(i_isolate, c"GetValidCompiledModuleBytes".as_ptr()));
        let instance = WasmEngine::sync_instantiate(
            get_wasm_engine(),
            i_isolate,
            &raw mut thrower,
            StreamTester::module_object(tester),
            MaybeDirectHandle::<JSReceiver>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
        .to_handle_checked();
        check!(!ErrorThrower::error(&raw const thrower), c"!thrower.error()");
        // Call the exported functions repeatedly until they are all tiered up.
        for export_name in rt::values_in(EXPORT_NAMES.p()) {
            VectorWasmExportedFunction::push_back_move(
                &raw mut exported_functions,
                indirect_handle_with_isolate::<WasmExportedFunction>(
                    get_exported_function(i_isolate, instance, export_name).to_handle_checked(),
                    i_isolate,
                ),
            );
        }
    }
    loop {
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        rt::scoped!(
            vector<*mut WasmCode, allocator<*mut WasmCode>>,
            all_code = {
                rt::temp!(t, PairWasmCodeVector);
                NativeModule::snapshot_code_table(
                    t.p(),
                    CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module),
                );
                vector::<*mut WasmCode, allocator<*mut WasmCode>>::new_move(&raw mut (*t.live()).first)
            }
        );
        if all_of_wasm_code(
            vector::<*mut WasmCode, allocator<*mut WasmCode>>::begin_mut(&raw mut all_code),
            vector::<*mut WasmCode, allocator<*mut WasmCode>>::end_mut(&raw mut all_code),
            |code: *const WasmCode| !code.is_null() && matches!(WasmCode::tier(code), ExecutionTier::Turbofan),
        ) {
            break;
        }
        let mut begin = VectorWasmExportedFunction::begin_mut(&raw mut exported_functions);
        let end = VectorWasmExportedFunction::end_mut(&raw mut exported_functions);
        while !eq_wrap_iter::<Handle<WasmExportedFunction>>(begin, end) {
            let exported_function = DirectHandle::<WasmExportedFunction>::from_handle(*begin.deref());
            let return_value = DirectHandle::<Object>::from_handle(
                Execution::call(
                    i_isolate,
                    DirectHandle::<Object>::from_direct_handle_wasm_exported_function(exported_function),
                    DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                        isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                    )),
                    ConstVector::<DirectHandle<Object>>::new(),
                )
                .to_handle_checked(),
            );
            check!(is_smi_object(return_value.deref_object()), c"IsSmi(*return_value)");
            check_eq!(
                0,
                cast::<TaggedObject, TaggedSmi, Smi, Object>(return_value.deref_object()).value(),
                c"0 == Cast<Smi>(*return_value).value()"
            );
            __wrap_iter::<*mut Handle<WasmExportedFunction>>::inc(&raw mut begin);
        }
        StreamTester::run_compiler_tasks(tester);
    }
    // Serialize the NativeModule.
    rt::object!(serializer = WasmSerializer::construct(CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module)));
    let size = WasmSerializer::get_serialized_native_module_size(serializer);
    rt::scoped!(vector<u8, allocator<u8>>, buffer = vector::<u8, allocator<u8>>::with_n_usize(size));
    check!(
        WasmSerializer::serialize_native_module(
            serializer,
            vector_of::<vector<u8, allocator<u8>>, u8>(&raw mut buffer)
        ),
        c"serializer.SerializeNativeModule(base::VectorOf(buffer))"
    );
    let mut result = ZoneBuffer::new(zone, size);
    ZoneBuffer::write(&raw mut result, vector::<u8, allocator<u8>>::data_mut(&raw mut buffer), size);
    result
}

/// Test that all bytes arrive before doing any compilation. finish_stream is
/// called immediately.
pub unsafe fn run_stream_test_all_bytes_arrive_immediately_stream_finishes_first(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let buffer = get_valid_module_bytes(StreamTester::zone(tester));
    StreamTester::on_bytes_received(
        tester,
        ZoneBuffer::begin(&raw const buffer),
        rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize,
    );
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_fulfilled(tester), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called immediately.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_all_bytes_arrive_immediately_stream_finishes_first(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 476)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 476), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 476), UniquePtrStreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest>, UniquePtrStreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest>::new_streaming_compilation_test_async_test_all_bytes_arrive_immediately_stream_finishes_first_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called immediately.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_all_bytes_arrive_immediately_stream_finishes_first(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ALL_BYTES_ARRIVE_IMMEDIATELY_STREAM_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_all_bytes_arrive_immediately_stream_finishes_first_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ALL_BYTES_ARRIVE_IMMEDIATELY_STREAM_FINISHES_FIRST_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 476)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 476), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 476), UniquePtrStreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest>, UniquePtrStreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest>::new_streaming_compilation_test_single_threaded_test_all_bytes_arrive_immediately_stream_finishes_first_test())).0) as *mut TestFactoryBase)
    };
}

impl StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_ALL_BYTES_ARRIVE_IMMEDIATELY_STREAM_FINISHES_FIRST_TEST_VTABLE
        );
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called immediately.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ALL_BYTES_ARRIVE_IMMEDIATELY_STREAM_FINISHES_FIRST_TEST_VTABLE);
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called immediately.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ALL_BYTES_ARRIVE_IMMEDIATELY_STREAM_FINISHES_FIRST_TEST_VTABLE:
    rt::Const<(rt::VTable<StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTestVtable {
            destroy: StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest::destroy,
            delete: |p0| unsafe {
                StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
            test_body: StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTestVtable {
    pub destroy:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest),
    pub delete:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest),
    pub set_up:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest),
    pub tear_down:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest),
    pub test_body:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ALL_BYTES_ARRIVE_IMMEDIATELY_STREAM_FINISHES_FIRST_TEST_VTABLE: rt::Const<(rt::VTable<StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTestVtable { destroy: StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest::destroy, delete: |p0| unsafe {
        StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) }, test_body: StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

/// Test that all bytes arrive before doing any compilation. finish_stream is
/// called after the compilation is done.
pub unsafe fn run_stream_test_all_bytes_arrive_aot_compiler_finishes_first(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let buffer = get_valid_module_bytes(StreamTester::zone(tester));
    StreamTester::on_bytes_received(
        tester,
        ZoneBuffer::begin(&raw const buffer),
        rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize,
    );
    StreamTester::run_compiler_tasks(tester);
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_fulfilled(tester), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called after the compilation is done.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_all_bytes_arrive_aot_compiler_finishes_first(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ALL_BYTES_ARRIVE_AOT_COMPILER_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_all_bytes_arrive_aot_compiler_finishes_first_test_test_info()
{
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ALL_BYTES_ARRIVE_AOT_COMPILER_FINISHES_FIRST_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestAllBytesArriveAOTCompilerFinishesFirst".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 490)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 490), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 490), UniquePtrStreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest>, UniquePtrStreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest>::new_streaming_compilation_test_async_test_all_bytes_arrive_aot_compiler_finishes_first_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called after the compilation is done.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_all_bytes_arrive_aot_compiler_finishes_first(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ALL_BYTES_ARRIVE_AOT_COMPILER_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_all_bytes_arrive_aot_compiler_finishes_first_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ALL_BYTES_ARRIVE_AOT_COMPILER_FINISHES_FIRST_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 490)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 490), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 490), UniquePtrStreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest>, UniquePtrStreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest>::new_streaming_compilation_test_single_threaded_test_all_bytes_arrive_aot_compiler_finishes_first_test())).0) as *mut TestFactoryBase)
    };
}

impl StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ALL_BYTES_ARRIVE_AOT_COMPILER_FINISHES_FIRST_TEST_VTABLE);
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called after the compilation is done.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ALL_BYTES_ARRIVE_AOT_COMPILER_FINISHES_FIRST_TEST_VTABLE
        );
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called after the compilation is done.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ALL_BYTES_ARRIVE_AOT_COMPILER_FINISHES_FIRST_TEST_VTABLE: rt::Const<
    (rt::VTable<StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTestVtable {
        destroy: StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ALL_BYTES_ARRIVE_AOT_COMPILER_FINISHES_FIRST_TEST_VTABLE:
    rt::Const<(rt::VTable<StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTestVtable {
            destroy: StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest::destroy,
            delete: |p0| unsafe {
                StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
            test_body: StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn get_function_offset(isolate: *mut isolate::Isolate, bytes: ConstVector<u8>, index: usize) -> usize {
    let mut unused_detected_features = WasmDetectedFeatures::new();
    rt::object!(
        Result<shared_ptr<WasmModule>>,
        result = decode_wasm_module(WasmEnabledFeatures::all(), bytes, false, &raw mut unused_detected_features)
    );
    check!(Result::<shared_ptr<WasmModule>>::ok(result), c"result.ok()");
    let func = vector::<WasmFunction, allocator<WasmFunction>>::index_mut(
        &raw mut (*(*Result::<shared_ptr<WasmModule>>::value(result)).arrow()).functions,
        index,
    ) as *const WasmFunction;
    (*func).code.offset() as usize
}

/// Test that some functions come in the beginning, some come after some
/// functions already got compiled.
pub unsafe fn run_stream_test_cut_after_one_function_stream_finishes_first(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut buffer = get_valid_module_bytes(StreamTester::zone(tester));
    let i_isolate = isolate as *mut isolate::Isolate;
    let offset = get_function_offset(
        i_isolate,
        vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>(&raw mut buffer).to_u8_vector(),
        1,
    );
    StreamTester::on_bytes_received(tester, ZoneBuffer::begin(&raw const buffer), offset);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_pending(tester), c"tester.IsPromisePending()");
    StreamTester::on_bytes_received(
        tester,
        ZoneBuffer::begin(&raw const buffer).add(offset),
        ZoneBuffer::size(&raw const buffer).wrapping_sub(offset),
    );
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_fulfilled(tester), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_cut_after_one_function_stream_finishes_first(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_CUT_AFTER_ONE_FUNCTION_STREAM_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_cut_after_one_function_stream_finishes_first_test_test_info()
{
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_CUT_AFTER_ONE_FUNCTION_STREAM_FINISHES_FIRST_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestCutAfterOneFunctionStreamFinishesFirst".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 515)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 515), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 515), UniquePtrStreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest>, UniquePtrStreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest>::new_streaming_compilation_test_async_test_cut_after_one_function_stream_finishes_first_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_cut_after_one_function_stream_finishes_first(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_CUT_AFTER_ONE_FUNCTION_STREAM_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_cut_after_one_function_stream_finishes_first_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_CUT_AFTER_ONE_FUNCTION_STREAM_FINISHES_FIRST_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 515)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 515), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 515), UniquePtrStreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest>, UniquePtrStreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest>::new_streaming_compilation_test_single_threaded_test_cut_after_one_function_stream_finishes_first_test())).0) as *mut TestFactoryBase)
    };
}

impl StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_CUT_AFTER_ONE_FUNCTION_STREAM_FINISHES_FIRST_TEST_VTABLE);
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_CUT_AFTER_ONE_FUNCTION_STREAM_FINISHES_FIRST_TEST_VTABLE
        );
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_CUT_AFTER_ONE_FUNCTION_STREAM_FINISHES_FIRST_TEST_VTABLE: rt::Const<
    (rt::VTable<StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTestVtable {
        destroy: StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_CUT_AFTER_ONE_FUNCTION_STREAM_FINISHES_FIRST_TEST_VTABLE:
    rt::Const<(rt::VTable<StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTestVtable {
            destroy: StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest::destroy,
            delete: |p0| unsafe {
                StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
            test_body: StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

/// Test that some functions come in the beginning, some come after some
/// functions already got compiled. Call finish_stream after the compilation is
/// done.
pub unsafe fn run_stream_test_cut_after_one_function_compiler_finishes_first(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut buffer = get_valid_module_bytes(StreamTester::zone(tester));
    let i_isolate = isolate as *mut isolate::Isolate;
    let offset = get_function_offset(
        i_isolate,
        vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>(&raw mut buffer).to_u8_vector(),
        1,
    );
    StreamTester::on_bytes_received(tester, ZoneBuffer::begin(&raw const buffer), offset);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_pending(tester), c"tester.IsPromisePending()");
    StreamTester::on_bytes_received(
        tester,
        ZoneBuffer::begin(&raw const buffer).add(offset),
        ZoneBuffer::size(&raw const buffer).wrapping_sub(offset),
    );
    StreamTester::run_compiler_tasks(tester);
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_fulfilled(tester), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled. Call finish_stream after the compilation is
        // done.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_cut_after_one_function_compiler_finishes_first(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_CUT_AFTER_ONE_FUNCTION_COMPILER_FINISHES_FIRST_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_cut_after_one_function_compiler_finishes_first_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_CUT_AFTER_ONE_FUNCTION_COMPILER_FINISHES_FIRST_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestCutAfterOneFunctionCompilerFinishesFirst".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 533)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 533), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 533), UniquePtrStreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest>, UniquePtrStreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest>::new_streaming_compilation_test_async_test_cut_after_one_function_compiler_finishes_first_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled. Call finish_stream after the compilation is
        // done.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_cut_after_one_function_compiler_finishes_first(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_CUT_AFTER_ONE_FUNCTION_COMPILER_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_cut_after_one_function_compiler_finishes_first_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_CUT_AFTER_ONE_FUNCTION_COMPILER_FINISHES_FIRST_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 533)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 533), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 533), UniquePtrStreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest>, UniquePtrStreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest>::new_streaming_compilation_test_single_threaded_test_cut_after_one_function_compiler_finishes_first_test())).0) as *mut TestFactoryBase)
    };
}

impl StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_CUT_AFTER_ONE_FUNCTION_COMPILER_FINISHES_FIRST_TEST_VTABLE
        );
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled. Call finish_stream after the compilation is
        // done.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_CUT_AFTER_ONE_FUNCTION_COMPILER_FINISHES_FIRST_TEST_VTABLE
        );
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled. Call finish_stream after the compilation is
        // done.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_CUT_AFTER_ONE_FUNCTION_COMPILER_FINISHES_FIRST_TEST_VTABLE: rt::Const<
    (rt::VTable<StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTestVtable {
        destroy: StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest),
    pub tear_down:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest),
    pub test_body:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_CUT_AFTER_ONE_FUNCTION_COMPILER_FINISHES_FIRST_TEST_VTABLE: rt::Const<(rt::VTable<StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTestVtable { destroy: StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest::destroy, delete: |p0| unsafe {
        StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) }, test_body: StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

/// Create a module with an invalid global section.
pub unsafe fn get_module_with_invalid_section(zone: *mut Zone) -> ZoneBuffer {
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    let sigs = rt::room!(TestSignatures);
    rt::object!(builder = WasmModuleBuilder::construct(zone));
    // Add an invalid global to the module. The decoder will fail there.
    WasmModuleBuilder::add_global(builder, WASM_VOID.base.to_value_type(), true, WasmInitExpr::global_get(12));
    let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_iii());
    WasmFunctionBuilder::emit_code(f, initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_END as u8]));
    let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_iii());
    WasmFunctionBuilder::emit_code(f, initializer_list::of(&[EXPR_LOCAL_GET as u8, 1, EXPR_END as u8]));
    let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_iii());
    WasmFunctionBuilder::emit_code(f, initializer_list::of(&[EXPR_LOCAL_GET as u8, 2, EXPR_END as u8]));
    WasmModuleBuilder::write_to(builder, &raw mut buffer);
    buffer
}

/// Test an error in a section, found by the ModuleDecoder.
pub unsafe fn run_stream_test_error_in_section_stream_finishes_first(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let buffer = get_module_with_invalid_section(StreamTester::zone(tester));
    StreamTester::on_bytes_received(
        tester,
        ZoneBuffer::begin(&raw const buffer),
        rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize,
    );
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_rejected(tester), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test an error in a section, found by the ModuleDecoder.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_error_in_section_stream_finishes_first(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_STREAM_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_error_in_section_stream_finishes_first_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_STREAM_FINISHES_FIRST_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestErrorInSectionStreamFinishesFirst".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 573)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 573), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 573), UniquePtrStreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest>, UniquePtrStreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest>::new_streaming_compilation_test_async_test_error_in_section_stream_finishes_first_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test an error in a section, found by the ModuleDecoder.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_error_in_section_stream_finishes_first(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_STREAM_FINISHES_FIRST_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_error_in_section_stream_finishes_first_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_STREAM_FINISHES_FIRST_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestErrorInSectionStreamFinishesFirst".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 573)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 573), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 573), UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest>, UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest>::new_streaming_compilation_test_single_threaded_test_error_in_section_stream_finishes_first_test())).0) as *mut TestFactoryBase)
    };
}

impl StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_STREAM_FINISHES_FIRST_TEST_VTABLE);
        // Test an error in a section, found by the ModuleDecoder.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_STREAM_FINISHES_FIRST_TEST_VTABLE
        );
        // Test an error in a section, found by the ModuleDecoder.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_STREAM_FINISHES_FIRST_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTestVtable {
        destroy: StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_STREAM_FINISHES_FIRST_TEST_VTABLE:
    rt::Const<(rt::VTable<StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTestVtable {
            destroy: StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest::destroy,
            delete: |p0| unsafe {
                StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
            test_body: StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn run_stream_test_error_in_section_compiler_finishes_first(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let buffer = get_module_with_invalid_section(StreamTester::zone(tester));
    StreamTester::on_bytes_received(
        tester,
        ZoneBuffer::begin(&raw const buffer),
        rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize,
    );
    StreamTester::run_compiler_tasks(tester);
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_rejected(tester), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_error_in_section_compiler_finishes_first(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_COMPILER_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_error_in_section_compiler_finishes_first_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_COMPILER_FINISHES_FIRST_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestErrorInSectionCompilerFinishesFirst".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 585)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 585), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 585), UniquePtrStreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest>, UniquePtrStreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest>::new_streaming_compilation_test_async_test_error_in_section_compiler_finishes_first_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_error_in_section_compiler_finishes_first(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_COMPILER_FINISHES_FIRST_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_error_in_section_compiler_finishes_first_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_COMPILER_FINISHES_FIRST_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestErrorInSectionCompilerFinishesFirst".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 585)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 585), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 585), UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest>, UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest>::new_streaming_compilation_test_single_threaded_test_error_in_section_compiler_finishes_first_test())).0) as *mut TestFactoryBase)
    };
}

impl StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_COMPILER_FINISHES_FIRST_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_COMPILER_FINISHES_FIRST_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_COMPILER_FINISHES_FIRST_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTestVtable {
        destroy: StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_COMPILER_FINISHES_FIRST_TEST_VTABLE:
    rt::Const<(rt::VTable<StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTestVtable {
            destroy: StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest::destroy,
            delete: |p0| unsafe {
                StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
            test_body: StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn run_stream_test_error_in_section_with_cuts(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    let buffer = get_module_with_invalid_section(StreamTester::zone(tester));
    let mut current = ZoneBuffer::begin(&raw const buffer) as *const u8;
    let mut remaining = rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize;
    while current < ZoneBuffer::end(&raw const buffer) as *const u8 {
        let size = remaining.min(10);
        StreamTester::on_bytes_received(tester, current, size);
        StreamTester::run_compiler_tasks(tester);
        current = current.add(10);
        remaining = remaining.wrapping_sub(size);
    }
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_rejected(tester), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInSectionWithCutsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestErrorInSectionWithCutsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_error_in_section_with_cuts(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_WITH_CUTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_error_in_section_with_cuts_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_WITH_CUTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestErrorInSectionWithCuts".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 597)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 597), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 597), UniquePtrStreamingCompilationTestAsyncTestErrorInSectionWithCutsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestErrorInSectionWithCutsTest>, UniquePtrStreamingCompilationTestAsyncTestErrorInSectionWithCutsTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestErrorInSectionWithCutsTest>::new_streaming_compilation_test_async_test_error_in_section_with_cuts_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_error_in_section_with_cuts(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_WITH_CUTS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_error_in_section_with_cuts_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_WITH_CUTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestErrorInSectionWithCuts".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 597)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 597), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 597), UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest>, UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest>::new_streaming_compilation_test_single_threaded_test_error_in_section_with_cuts_test())).0) as *mut TestFactoryBase)
    };
}

impl StreamingCompilationTestAsyncTestErrorInSectionWithCutsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_WITH_CUTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_WITH_CUTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInSectionWithCutsTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionWithCutsTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionWithCutsTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionWithCutsTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionWithCutsTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionWithCutsTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestErrorInSectionWithCutsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_WITH_CUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestErrorInSectionWithCutsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestErrorInSectionWithCutsTestVtable {
        destroy: StreamingCompilationTestAsyncTestErrorInSectionWithCutsTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestErrorInSectionWithCutsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestErrorInSectionWithCutsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_WITH_CUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn get_module_with_invalid_section_size(zone: *mut Zone) -> ZoneBuffer {
    // We get a valid module and overwrite the size of the first section with an
    // invalid value.
    let buffer = get_valid_module_bytes(zone);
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

pub unsafe fn run_stream_test_error_in_section_size_stream_finishes_first(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let buffer = get_module_with_invalid_section_size(StreamTester::zone(tester));
    StreamTester::on_bytes_received(
        tester,
        ZoneBuffer::begin(&raw const buffer),
        rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize,
    );
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_rejected(tester), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_error_in_section_size_stream_finishes_first(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_STREAM_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_error_in_section_size_stream_finishes_first_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_STREAM_FINISHES_FIRST_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestErrorInSectionSizeStreamFinishesFirst".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 631)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 631), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 631), UniquePtrStreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest>, UniquePtrStreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest>::new_streaming_compilation_test_async_test_error_in_section_size_stream_finishes_first_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_error_in_section_size_stream_finishes_first(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_STREAM_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_error_in_section_size_stream_finishes_first_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_STREAM_FINISHES_FIRST_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestErrorInSectionSizeStreamFinishesFirst".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 631)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 631), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 631), UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest>, UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest>::new_streaming_compilation_test_single_threaded_test_error_in_section_size_stream_finishes_first_test())).0) as *mut TestFactoryBase)
    };
}

impl StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_STREAM_FINISHES_FIRST_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_STREAM_FINISHES_FIRST_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_STREAM_FINISHES_FIRST_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTestVtable {
        destroy: StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_STREAM_FINISHES_FIRST_TEST_VTABLE:
    rt::Const<(rt::VTable<StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTestVtable {
            destroy: StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest::destroy,
            delete: |p0| unsafe {
                StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
            test_body: StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn run_stream_test_error_in_section_size_compiler_finishes_first(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let buffer = get_module_with_invalid_section_size(StreamTester::zone(tester));
    StreamTester::on_bytes_received(
        tester,
        ZoneBuffer::begin(&raw const buffer),
        rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize,
    );
    StreamTester::run_compiler_tasks(tester);
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_rejected(tester), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_error_in_section_size_compiler_finishes_first(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_COMPILER_FINISHES_FIRST_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_error_in_section_size_compiler_finishes_first_test_test_info()
{
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_COMPILER_FINISHES_FIRST_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestErrorInSectionSizeCompilerFinishesFirst".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 641)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 641), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 641), UniquePtrStreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest>, UniquePtrStreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest>::new_streaming_compilation_test_async_test_error_in_section_size_compiler_finishes_first_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_error_in_section_size_compiler_finishes_first(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_COMPILER_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_error_in_section_size_compiler_finishes_first_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_COMPILER_FINISHES_FIRST_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 641)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 641), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 641), UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest>, UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest>::new_streaming_compilation_test_single_threaded_test_error_in_section_size_compiler_finishes_first_test())).0) as *mut TestFactoryBase)
    };
}

impl StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_COMPILER_FINISHES_FIRST_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_COMPILER_FINISHES_FIRST_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_COMPILER_FINISHES_FIRST_TEST_VTABLE: rt::Const<
    (rt::VTable<StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTestVtable {
        destroy: StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest),
    pub tear_down:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest),
    pub test_body:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_COMPILER_FINISHES_FIRST_TEST_VTABLE:
    rt::Const<
        (rt::VTable<StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTestVtable>,),
    > = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_stream_test_error_in_section_size_with_cuts(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    let buffer = get_module_with_invalid_section_size(StreamTester::zone(tester));
    let mut current = ZoneBuffer::begin(&raw const buffer) as *const u8;
    let mut remaining = rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize;
    while current < ZoneBuffer::end(&raw const buffer) as *const u8 {
        let size = remaining.min(10);
        StreamTester::on_bytes_received(tester, current, size);
        StreamTester::run_compiler_tasks(tester);
        current = current.add(10);
        remaining = remaining.wrapping_sub(size);
    }
    StreamTester::run_compiler_tasks(tester);
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_rejected(tester), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_error_in_section_size_with_cuts(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_WITH_CUTS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_error_in_section_size_with_cuts_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_WITH_CUTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestErrorInSectionSizeWithCuts".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 652)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 652), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 652), UniquePtrStreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest>, UniquePtrStreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest>::new_streaming_compilation_test_async_test_error_in_section_size_with_cuts_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_error_in_section_size_with_cuts(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_WITH_CUTS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_error_in_section_size_with_cuts_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_WITH_CUTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestErrorInSectionSizeWithCuts".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 652)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 652), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 652), UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest>, UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest>::new_streaming_compilation_test_single_threaded_test_error_in_section_size_with_cuts_test())).0) as *mut TestFactoryBase)
    };
}

impl StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_WITH_CUTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_WITH_CUTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_WITH_CUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTestVtable {
        destroy: StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_WITH_CUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test an error in the code section, found by the ModuleDecoder. The error is a
/// functions count in the code section which differs from the functions count in
/// the function section.
pub unsafe fn run_stream_test_error_in_code_section_detected_by_module_decoder(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [
        /* body size */ 4 & (1u8 << 7).wrapping_sub(1),
        u32v_1_2!(),
        EXPR_LOCAL_GET as u8,
        0,
        /* body */ EXPR_END as u8,
    ];
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_MODULE_DECODER_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_MODULE_DECODER_BYTES.p()),
    );
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_rejected(tester), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test an error in the code section, found by the ModuleDecoder. The error is a
        // functions count in the code section which differs from the functions count in
        // the function section.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_error_in_code_section_detected_by_module_decoder(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_MODULE_DECODER_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_error_in_code_section_detected_by_module_decoder_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_MODULE_DECODER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestErrorInCodeSectionDetectedByModuleDecoder".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 674)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 674), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 674), UniquePtrStreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest>, UniquePtrStreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest>::new_streaming_compilation_test_async_test_error_in_code_section_detected_by_module_decoder_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test an error in the code section, found by the ModuleDecoder. The error is a
        // functions count in the code section which differs from the functions count in
        // the function section.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_error_in_code_section_detected_by_module_decoder(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_MODULE_DECODER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_error_in_code_section_detected_by_module_decoder_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_MODULE_DECODER_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 674)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 674), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 674), UniquePtrStreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest>, UniquePtrStreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest>::new_streaming_compilation_test_single_threaded_test_error_in_code_section_detected_by_module_decoder_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_STREAM_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_MODULE_DECODER_BYTES: rt::Const<[u8; 25]> =
    rt::Const::new([
        WASM_MAGIC as u8,
        (WASM_MAGIC >> 8) as u8,
        (WASM_MAGIC >> 16) as u8,
        (WASM_MAGIC >> 24) as u8,
        WASM_VERSION as u8,
        (WASM_VERSION >> 8) as u8,
        (WASM_VERSION >> 16) as u8,
        (WASM_VERSION >> 24) as u8,
        TYPE_SECTION_CODE as u8,
        (1 + 5) & ((1 << 7) - 1),
        1 & ((1 << 7) - 1),
        WASM_FUNCTION_TYPE_CODE,
        1,
        I32_CODE,
        1,
        I32_CODE,
        FUNCTION_SECTION_CODE as u8,
        (1 + 3) & ((1 << 7) - 1),
        3 & ((1 << 7) - 1),
        0,
        0,
        0,
        CODE_SECTION_CODE as u8,
        ((1 + size_of::<[i8; 5]>() * 2) & ((1 << 7) - 1)) as u8,
        2 & ((1 << 7) - 1),
    ]);

impl StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_MODULE_DECODER_TEST_VTABLE
        );
        // Test an error in the code section, found by the ModuleDecoder. The error is a
        // functions count in the code section which differs from the functions count in
        // the function section.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_MODULE_DECODER_TEST_VTABLE);
        // Test an error in the code section, found by the ModuleDecoder. The error is a
        // functions count in the code section which differs from the functions count in
        // the function section.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_MODULE_DECODER_TEST_VTABLE:
    rt::Const<(rt::VTable<StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTestVtable {
            destroy: StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest::destroy,
            delete: |p0| unsafe {
                StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
            test_body: StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTestVtable {
    pub destroy:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest),
    pub tear_down:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest),
    pub test_body:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_MODULE_DECODER_TEST_VTABLE: rt::Const<(rt::VTable<StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTestVtable { destroy: StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest::destroy, delete: |p0| unsafe {
        StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) }, test_body: StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub unsafe fn run_stream_test_section_order_error_with_empty_code_section(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    // Valid: Export, then Code.
    // Invalid: Code, then Export.
    rt::object!(tester_valid = StreamTester::construct(isolate));
    StreamTester::on_bytes_received(
        tester_valid,
        RUN_STREAM_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_VALID.p() as *const u8,
        rt::len(RUN_STREAM_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_VALID.p()),
    );
    StreamTester::finish_stream(tester_valid);
    StreamTester::run_compiler_tasks(tester_valid);
    check!(StreamTester::is_promise_fulfilled(tester_valid), c"tester_valid.IsPromiseFulfilled()");
    rt::object!(tester_invalid = StreamTester::construct(isolate));
    StreamTester::on_bytes_received(
        tester_invalid,
        RUN_STREAM_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_INVALID.p() as *const u8,
        rt::len(RUN_STREAM_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_INVALID.p()),
    );
    StreamTester::finish_stream(tester_invalid);
    StreamTester::run_compiler_tasks(tester_invalid);
    check!(StreamTester::is_promise_rejected(tester_invalid), c"tester_invalid.IsPromiseRejected()");
    let _cmp = cmp_ne_impl_usize(
        usize::MAX,
        string::find_str(StreamTester::error_message(tester_invalid), c"unexpected section <Export>".as_ptr(), 0),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"std::string::npos != tester_invalid.error_message().find(\"unexpected section <Export>\")"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_section_order_error_with_empty_code_section(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_section_order_error_with_empty_code_section_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestSectionOrderErrorWithEmptyCodeSection".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 710)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 710), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 710), UniquePtrStreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest>, UniquePtrStreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest>::new_streaming_compilation_test_async_test_section_order_error_with_empty_code_section_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_section_order_error_with_empty_code_section(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_section_order_error_with_empty_code_section_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestSectionOrderErrorWithEmptyCodeSection".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 710)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 710), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 710), UniquePtrStreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest>, UniquePtrStreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest>::new_streaming_compilation_test_single_threaded_test_section_order_error_with_empty_code_section_test())).0) as *mut TestFactoryBase)
    };
}

/// Valid: Export, then Code.
pub static RUN_STREAM_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_VALID: rt::Const<[u8; 14]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    EXPORT_SECTION_CODE as u8,
    1,
    0 & ((1 << 7) - 1),
    CODE_SECTION_CODE as u8,
    1,
    0 & ((1 << 7) - 1),
]);

/// Invalid: Code, then Export.
pub static RUN_STREAM_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_INVALID: rt::Const<[u8; 14]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    CODE_SECTION_CODE as u8,
    1,
    0 & ((1 << 7) - 1),
    EXPORT_SECTION_CODE as u8,
    1,
    0 & ((1 << 7) - 1),
]);

impl StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTestVtable {
        destroy: StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_TEST_VTABLE:
    rt::Const<(rt::VTable<StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTestVtable {
            destroy: StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest::destroy,
            delete: |p0| unsafe {
                StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
            test_body: StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn run_stream_test_section_order_error_with_non_empty_code_section(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    // Valid: Export, then Code.
    // Invalid: Code, then Export.
    rt::object!(tester_valid = StreamTester::construct(isolate));
    StreamTester::on_bytes_received(
        tester_valid,
        RUN_STREAM_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_VALID.p() as *const u8,
        rt::len(RUN_STREAM_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_VALID.p()),
    );
    StreamTester::finish_stream(tester_valid);
    StreamTester::run_compiler_tasks(tester_valid);
    check!(StreamTester::is_promise_fulfilled(tester_valid), c"tester_valid.IsPromiseFulfilled()");
    rt::object!(tester_invalid = StreamTester::construct(isolate));
    StreamTester::on_bytes_received(
        tester_invalid,
        RUN_STREAM_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_INVALID.p() as *const u8,
        rt::len(RUN_STREAM_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_INVALID.p()),
    );
    StreamTester::finish_stream(tester_invalid);
    StreamTester::run_compiler_tasks(tester_invalid);
    check!(StreamTester::is_promise_rejected(tester_invalid), c"tester_invalid.IsPromiseRejected()");
    let _cmp = cmp_ne_impl_usize(
        usize::MAX,
        string::find_str(StreamTester::error_message(tester_invalid), c"unexpected section <Export>".as_ptr(), 0),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"std::string::npos != tester_invalid.error_message().find(\"unexpected section <Export>\")"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_section_order_error_with_non_empty_code_section(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_section_order_error_with_non_empty_code_section_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestSectionOrderErrorWithNonEmptyCodeSection".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 733)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 733), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 733), UniquePtrStreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest>, UniquePtrStreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest>::new_streaming_compilation_test_async_test_section_order_error_with_non_empty_code_section_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_section_order_error_with_non_empty_code_section(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_section_order_error_with_non_empty_code_section_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 733)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 733), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 733), UniquePtrStreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest>, UniquePtrStreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest>::new_streaming_compilation_test_single_threaded_test_section_order_error_with_non_empty_code_section_test())).0) as *mut TestFactoryBase)
    };
}

/// Valid: Export, then Code.
pub static RUN_STREAM_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_VALID: rt::Const<[u8; 27]> =
    rt::Const::new([
        WASM_MAGIC as u8,
        (WASM_MAGIC >> 8) as u8,
        (WASM_MAGIC >> 16) as u8,
        (WASM_MAGIC >> 24) as u8,
        WASM_VERSION as u8,
        (WASM_VERSION >> 8) as u8,
        (WASM_VERSION >> 16) as u8,
        (WASM_VERSION >> 24) as u8,
        TYPE_SECTION_CODE as u8,
        4,
        1 & ((1 << 7) - 1),
        WASM_FUNCTION_TYPE_CODE,
        0,
        0,
        FUNCTION_SECTION_CODE as u8,
        2,
        1 & ((1 << 7) - 1),
        0 & ((1 << 7) - 1),
        EXPORT_SECTION_CODE as u8,
        1,
        0 & ((1 << 7) - 1),
        CODE_SECTION_CODE as u8,
        4,
        1 & ((1 << 7) - 1),
        2,
        0,
        EXPR_END as u8,
    ]);

/// Invalid: Code, then Export.
pub static RUN_STREAM_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_INVALID: rt::Const<[u8; 27]> =
    rt::Const::new([
        WASM_MAGIC as u8,
        (WASM_MAGIC >> 8) as u8,
        (WASM_MAGIC >> 16) as u8,
        (WASM_MAGIC >> 24) as u8,
        WASM_VERSION as u8,
        (WASM_VERSION >> 8) as u8,
        (WASM_VERSION >> 16) as u8,
        (WASM_VERSION >> 24) as u8,
        TYPE_SECTION_CODE as u8,
        4,
        1 & ((1 << 7) - 1),
        WASM_FUNCTION_TYPE_CODE,
        0,
        0,
        FUNCTION_SECTION_CODE as u8,
        2,
        1 & ((1 << 7) - 1),
        0 & ((1 << 7) - 1),
        CODE_SECTION_CODE as u8,
        4,
        1 & ((1 << 7) - 1),
        2,
        0,
        EXPR_END as u8,
        EXPORT_SECTION_CODE as u8,
        1,
        0 & ((1 << 7) - 1),
    ]);

impl StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_TEST_VTABLE:
    rt::Const<(rt::VTable<StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTestVtable {
            destroy: StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest::destroy,
            delete: |p0| unsafe {
                StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
            test_body: StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest),
    pub tear_down:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest),
    pub test_body:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_TEST_VTABLE: rt::Const<(rt::VTable<StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTestVtable { destroy: StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest::destroy, delete: |p0| unsafe {
        StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) }, test_body: StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

/// Test an error in the code section, found by the StreamingDecoder. The error
/// is an invalid function body size, so that there are not enough bytes in the
/// code section for the function body.
pub unsafe fn run_stream_test_error_in_code_section_detected_by_streaming_decoder(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [
        /* !!! invalid body size !!! */ 26 & (1u8 << 7).wrapping_sub(1),
        u32v_1_2!(),
        EXPR_LOCAL_GET as u8,
        0,
        /* body */ EXPR_END as u8,
    ];
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_STREAMING_DECODER_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_STREAMING_DECODER_BYTES.p()),
    );
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_rejected(tester), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test an error in the code section, found by the StreamingDecoder. The error
        // is an invalid function body size, so that there are not enough bytes in the
        // code section for the function body.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_error_in_code_section_detected_by_streaming_decoder(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_STREAMING_DECODER_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_error_in_code_section_detected_by_streaming_decoder_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_STREAMING_DECODER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestErrorInCodeSectionDetectedByStreamingDecoder".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 765)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 765), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 765), UniquePtrStreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest>, UniquePtrStreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest>::new_streaming_compilation_test_async_test_error_in_code_section_detected_by_streaming_decoder_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test an error in the code section, found by the StreamingDecoder. The error
        // is an invalid function body size, so that there are not enough bytes in the
        // code section for the function body.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_error_in_code_section_detected_by_streaming_decoder(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_STREAMING_DECODER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_error_in_code_section_detected_by_streaming_decoder_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_STREAMING_DECODER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 765)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 765), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 765), UniquePtrStreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest>, UniquePtrStreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest>::new_streaming_compilation_test_single_threaded_test_error_in_code_section_detected_by_streaming_decoder_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_STREAM_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_STREAMING_DECODER_BYTES: rt::Const<[u8; 25]> =
    rt::Const::new([
        WASM_MAGIC as u8,
        (WASM_MAGIC >> 8) as u8,
        (WASM_MAGIC >> 16) as u8,
        (WASM_MAGIC >> 24) as u8,
        WASM_VERSION as u8,
        (WASM_VERSION >> 8) as u8,
        (WASM_VERSION >> 16) as u8,
        (WASM_VERSION >> 24) as u8,
        TYPE_SECTION_CODE as u8,
        (1 + 5) & ((1 << 7) - 1),
        1 & ((1 << 7) - 1),
        WASM_FUNCTION_TYPE_CODE,
        1,
        I32_CODE,
        1,
        I32_CODE,
        FUNCTION_SECTION_CODE as u8,
        (1 + 3) & ((1 << 7) - 1),
        3 & ((1 << 7) - 1),
        0,
        0,
        0,
        CODE_SECTION_CODE as u8,
        ((1 + size_of::<[i8; 5]>() * 3) & ((1 << 7) - 1)) as u8,
        3 & ((1 << 7) - 1),
    ]);

impl StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_STREAMING_DECODER_TEST_VTABLE
        );
        // Test an error in the code section, found by the StreamingDecoder. The error
        // is an invalid function body size, so that there are not enough bytes in the
        // code section for the function body.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_STREAMING_DECODER_TEST_VTABLE);
        // Test an error in the code section, found by the StreamingDecoder. The error
        // is an invalid function body size, so that there are not enough bytes in the
        // code section for the function body.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_STREAMING_DECODER_TEST_VTABLE:
    rt::Const<(rt::VTable<StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTestVtable {
            destroy: StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest::destroy,
            delete: |p0| unsafe {
                StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
            test_body: StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTestVtable {
    pub destroy:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest),
    pub delete:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest),
    pub set_up:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest),
    pub tear_down:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest),
    pub test_body:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_STREAMING_DECODER_TEST_VTABLE: rt::Const<(rt::VTable<StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTestVtable { destroy: StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest::destroy, delete: |p0| unsafe {
        StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) }, test_body: StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

/// Test an error in the code section, found by the Compiler. The error is an
/// invalid return type.
pub unsafe fn run_stream_test_error_in_code_section_detected_by_compiler(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [u32v_1_4!(), u32v_1_2!(), EXPR_LOCAL_GET as u8, 0, /* body */ EXPR_END as u8];
    let mut invalid_code: [u8; 5] = [u32v_1_4!(), u32v_1_2!(), EXPR_I64_CONST as u8, 0, /* body */ EXPR_END as u8];
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_COMPILER_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_COMPILER_BYTES.p()),
    );
    StreamTester::run_compiler_tasks(tester);
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::run_compiler_tasks(tester);
    StreamTester::on_bytes_received(tester, &raw mut invalid_code as *const u8, arraysize!(invalid_code));
    StreamTester::run_compiler_tasks(tester);
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::run_compiler_tasks(tester);
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_rejected(tester), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test an error in the code section, found by the Compiler. The error is an
        // invalid return type.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_error_in_code_section_detected_by_compiler(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_COMPILER_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_error_in_code_section_detected_by_compiler_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_COMPILER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestErrorInCodeSectionDetectedByCompiler".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 804)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 804), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 804), UniquePtrStreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest>, UniquePtrStreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest>::new_streaming_compilation_test_async_test_error_in_code_section_detected_by_compiler_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test an error in the code section, found by the Compiler. The error is an
        // invalid return type.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_error_in_code_section_detected_by_compiler(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_COMPILER_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_error_in_code_section_detected_by_compiler_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_COMPILER_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestErrorInCodeSectionDetectedByCompiler".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 804)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 804), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 804), UniquePtrStreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest>, UniquePtrStreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest>::new_streaming_compilation_test_single_threaded_test_error_in_code_section_detected_by_compiler_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_STREAM_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_COMPILER_BYTES: rt::Const<[u8; 25]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    1,
    I32_CODE,
    1,
    I32_CODE,
    FUNCTION_SECTION_CODE as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    CODE_SECTION_CODE as u8,
    ((1 + size_of::<[i8; 5]>() * 2 + size_of::<[i8; 5]>()) & ((1 << 7) - 1)) as u8,
    3 & ((1 << 7) - 1),
]);

impl StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_COMPILER_TEST_VTABLE);
        // Test an error in the code section, found by the Compiler. The error is an
        // invalid return type.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_COMPILER_TEST_VTABLE
        );
        // Test an error in the code section, found by the Compiler. The error is an
        // invalid return type.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_COMPILER_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTestVtable {
        destroy: StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_COMPILER_TEST_VTABLE:
    rt::Const<(rt::VTable<StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTestVtable {
            destroy: StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest::destroy,
            delete: |p0| unsafe {
                StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
            test_body: StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

/// Test Abort before any bytes arrive.
pub unsafe fn run_stream_test_abort_immediately(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    StreamingDecoder::abort(rt::scoped(StreamTester::stream(tester)).0.arrow());
    StreamTester::run_compiler_tasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortImmediatelyTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestAbortImmediatelyTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test Abort before any bytes arrive.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_immediately(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_IMMEDIATELY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_immediately_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_IMMEDIATELY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"AsyncTestAbortImmediately".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                852,
            ))
            .0,
            get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 852
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                852,
            ),
            UniquePtrStreamingCompilationTestAsyncTestAbortImmediatelyTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<StreamingCompilationTestAsyncTestAbortImmediatelyTest>,
                    UniquePtrStreamingCompilationTestAsyncTestAbortImmediatelyTest,
                >(TestFactoryImpl::<
                    StreamingCompilationTestAsyncTestAbortImmediatelyTest,
                >::new_streaming_compilation_test_async_test_abort_immediately_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortImmediatelyTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestAbortImmediatelyTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test Abort before any bytes arrive.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_immediately(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_IMMEDIATELY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_immediately_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_IMMEDIATELY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SingleThreadedTestAbortImmediately".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                852,
            ))
            .0,
            get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 852
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                852,
            ),
            UniquePtrStreamingCompilationTestSingleThreadedTestAbortImmediatelyTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<StreamingCompilationTestSingleThreadedTestAbortImmediatelyTest>,
                        UniquePtrStreamingCompilationTestSingleThreadedTestAbortImmediatelyTest,
                    >(TestFactoryImpl::<
                        StreamingCompilationTestSingleThreadedTestAbortImmediatelyTest,
                    >::new_streaming_compilation_test_single_threaded_test_abort_immediately_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl StreamingCompilationTestAsyncTestAbortImmediatelyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_IMMEDIATELY_TEST_VTABLE);
        // Test Abort before any bytes arrive.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortImmediatelyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_IMMEDIATELY_TEST_VTABLE);
        // Test Abort before any bytes arrive.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortImmediatelyTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortImmediatelyTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortImmediatelyTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortImmediatelyTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortImmediatelyTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortImmediatelyTest),
    pub setup:
        unsafe fn(*mut StreamingCompilationTestAsyncTestAbortImmediatelyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_IMMEDIATELY_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestAbortImmediatelyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortImmediatelyTestVtable {
        destroy: StreamingCompilationTestAsyncTestAbortImmediatelyTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestAbortImmediatelyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestAbortImmediatelyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortImmediatelyTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortImmediatelyTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortImmediatelyTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortImmediatelyTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortImmediatelyTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortImmediatelyTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestAbortImmediatelyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_IMMEDIATELY_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestAbortImmediatelyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortImmediatelyTestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestAbortImmediatelyTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestAbortImmediatelyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestAbortImmediatelyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test Abort within a section.
pub unsafe fn run_stream_test_abort_within_section1(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_ABORT_WITHIN_SECTION1_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_ABORT_WITHIN_SECTION1_BYTES.p()),
    );
    StreamTester::run_compiler_tasks(tester);
    StreamingDecoder::abort(rt::scoped(StreamTester::stream(tester)).0.arrow());
    StreamTester::run_compiler_tasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortWithinSection1Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestAbortWithinSection1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test Abort within a section.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_within_section1(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_WITHIN_SECTION1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_within_section1_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_WITHIN_SECTION1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestAbortWithinSection1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 859)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 859), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 859), UniquePtrStreamingCompilationTestAsyncTestAbortWithinSection1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestAbortWithinSection1Test>, UniquePtrStreamingCompilationTestAsyncTestAbortWithinSection1Test>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAbortWithinSection1Test>::new_streaming_compilation_test_async_test_abort_within_section1_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortWithinSection1Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestAbortWithinSection1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test Abort within a section.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_within_section1(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_WITHIN_SECTION1_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_within_section1_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_WITHIN_SECTION1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestAbortWithinSection1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 859)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 859), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 859), UniquePtrStreamingCompilationTestSingleThreadedTestAbortWithinSection1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestAbortWithinSection1Test>, UniquePtrStreamingCompilationTestSingleThreadedTestAbortWithinSection1Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortWithinSection1Test>::new_streaming_compilation_test_single_threaded_test_abort_within_section1_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_STREAM_TEST_ABORT_WITHIN_SECTION1_BYTES: rt::Const<[u8; 11]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
]);

impl StreamingCompilationTestAsyncTestAbortWithinSection1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_WITHIN_SECTION1_TEST_VTABLE);
        // Test Abort within a section.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortWithinSection1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_WITHIN_SECTION1_TEST_VTABLE);
        // Test Abort within a section.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortWithinSection1TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortWithinSection1Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortWithinSection1Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortWithinSection1Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortWithinSection1Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortWithinSection1Test),
    pub setup:
        unsafe fn(*mut StreamingCompilationTestAsyncTestAbortWithinSection1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_WITHIN_SECTION1_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestAbortWithinSection1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortWithinSection1TestVtable {
        destroy: StreamingCompilationTestAsyncTestAbortWithinSection1Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestAbortWithinSection1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestAbortWithinSection1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortWithinSection1TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortWithinSection1Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortWithinSection1Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortWithinSection1Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortWithinSection1Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortWithinSection1Test),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestAbortWithinSection1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_WITHIN_SECTION1_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestAbortWithinSection1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortWithinSection1TestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestAbortWithinSection1Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestAbortWithinSection1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestAbortWithinSection1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test Abort within a section.
pub unsafe fn run_stream_test_abort_within_section2(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_ABORT_WITHIN_SECTION2_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_ABORT_WITHIN_SECTION2_BYTES.p()),
    );
    StreamTester::run_compiler_tasks(tester);
    StreamingDecoder::abort(rt::scoped(StreamTester::stream(tester)).0.arrow());
    StreamTester::run_compiler_tasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortWithinSection2Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestAbortWithinSection2Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test Abort within a section.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_within_section2(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_WITHIN_SECTION2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_within_section2_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_WITHIN_SECTION2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestAbortWithinSection2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 875)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 875), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 875), UniquePtrStreamingCompilationTestAsyncTestAbortWithinSection2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestAbortWithinSection2Test>, UniquePtrStreamingCompilationTestAsyncTestAbortWithinSection2Test>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAbortWithinSection2Test>::new_streaming_compilation_test_async_test_abort_within_section2_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortWithinSection2Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestAbortWithinSection2Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test Abort within a section.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_within_section2(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_WITHIN_SECTION2_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_within_section2_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_WITHIN_SECTION2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestAbortWithinSection2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 875)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 875), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 875), UniquePtrStreamingCompilationTestSingleThreadedTestAbortWithinSection2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestAbortWithinSection2Test>, UniquePtrStreamingCompilationTestSingleThreadedTestAbortWithinSection2Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortWithinSection2Test>::new_streaming_compilation_test_single_threaded_test_abort_within_section2_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_STREAM_TEST_ABORT_WITHIN_SECTION2_BYTES: rt::Const<[u8; 19]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    1,
    I32_CODE,
    1,
    I32_CODE,
    FUNCTION_SECTION_CODE as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
]);

impl StreamingCompilationTestAsyncTestAbortWithinSection2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_WITHIN_SECTION2_TEST_VTABLE);
        // Test Abort within a section.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortWithinSection2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_WITHIN_SECTION2_TEST_VTABLE);
        // Test Abort within a section.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortWithinSection2TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortWithinSection2Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortWithinSection2Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortWithinSection2Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortWithinSection2Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortWithinSection2Test),
    pub setup:
        unsafe fn(*mut StreamingCompilationTestAsyncTestAbortWithinSection2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_WITHIN_SECTION2_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestAbortWithinSection2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortWithinSection2TestVtable {
        destroy: StreamingCompilationTestAsyncTestAbortWithinSection2Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestAbortWithinSection2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestAbortWithinSection2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortWithinSection2TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortWithinSection2Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortWithinSection2Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortWithinSection2Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortWithinSection2Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortWithinSection2Test),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestAbortWithinSection2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_WITHIN_SECTION2_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestAbortWithinSection2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortWithinSection2TestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestAbortWithinSection2Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestAbortWithinSection2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestAbortWithinSection2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test Abort just before the code section.
pub unsafe fn run_stream_test_abort_after_section(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_ABORT_AFTER_SECTION_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_ABORT_AFTER_SECTION_BYTES.p()),
    );
    StreamTester::run_compiler_tasks(tester);
    StreamingDecoder::abort(rt::scoped(StreamTester::stream(tester)).0.arrow());
    StreamTester::run_compiler_tasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestAbortAfterSectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test Abort just before the code section.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_after_section(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_SECTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_after_section_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_SECTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"AsyncTestAbortAfterSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                895,
            ))
            .0,
            get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 895
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                895,
            ),
            UniquePtrStreamingCompilationTestAsyncTestAbortAfterSectionTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<StreamingCompilationTestAsyncTestAbortAfterSectionTest>,
                    UniquePtrStreamingCompilationTestAsyncTestAbortAfterSectionTest,
                >(TestFactoryImpl::<
                    StreamingCompilationTestAsyncTestAbortAfterSectionTest,
                >::new_streaming_compilation_test_async_test_abort_after_section_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterSectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test Abort just before the code section.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_after_section(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_SECTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_after_section_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_SECTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SingleThreadedTestAbortAfterSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                895,
            ))
            .0,
            get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 895
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                895,
            ),
            UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterSectionTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<StreamingCompilationTestSingleThreadedTestAbortAfterSectionTest>,
                        UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterSectionTest,
                    >(TestFactoryImpl::<
                        StreamingCompilationTestSingleThreadedTestAbortAfterSectionTest,
                    >::new_streaming_compilation_test_single_threaded_test_abort_after_section_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static RUN_STREAM_TEST_ABORT_AFTER_SECTION_BYTES: rt::Const<[u8; 16]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    1,
    I32_CODE,
    1,
    I32_CODE,
]);

impl StreamingCompilationTestAsyncTestAbortAfterSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_SECTION_TEST_VTABLE);
        // Test Abort just before the code section.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_SECTION_TEST_VTABLE);
        // Test Abort just before the code section.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterSectionTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterSectionTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterSectionTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterSectionTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterSectionTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterSectionTest),
    pub setup:
        unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterSectionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_SECTION_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestAbortAfterSectionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortAfterSectionTestVtable {
        destroy: StreamingCompilationTestAsyncTestAbortAfterSectionTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestAbortAfterSectionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestAbortAfterSectionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterSectionTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterSectionTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterSectionTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterSectionTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterSectionTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterSectionTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestAbortAfterSectionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_SECTION_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestAbortAfterSectionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortAfterSectionTestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestAbortAfterSectionTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestAbortAfterSectionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestAbortAfterSectionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test Abort after the function count in the code section. The compiler tasks
/// execute before the abort.
pub unsafe fn run_stream_test_abort_after_functions_count1(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_ABORT_AFTER_FUNCTIONS_COUNT1_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_ABORT_AFTER_FUNCTIONS_COUNT1_BYTES.p()),
    );
    StreamTester::run_compiler_tasks(tester);
    StreamingDecoder::abort(rt::scoped(StreamTester::stream(tester)).0.arrow());
    StreamTester::run_compiler_tasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test Abort after the function count in the code section. The compiler tasks
        // execute before the abort.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_after_functions_count1(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTIONS_COUNT1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_after_functions_count1_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTIONS_COUNT1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"AsyncTestAbortAfterFunctionsCount1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                912,
            ))
            .0,
            get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 912
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                912,
            ),
            UniquePtrStreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test>,
                        UniquePtrStreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test,
                    >(TestFactoryImpl::<
                        StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test,
                    >::new_streaming_compilation_test_async_test_abort_after_functions_count1_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test Abort after the function count in the code section. The compiler tasks
        // execute before the abort.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_after_functions_count1(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTIONS_COUNT1_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_after_functions_count1_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTIONS_COUNT1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestAbortAfterFunctionsCount1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 912)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 912), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 912), UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test>, UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test>::new_streaming_compilation_test_single_threaded_test_abort_after_functions_count1_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_STREAM_TEST_ABORT_AFTER_FUNCTIONS_COUNT1_BYTES: rt::Const<[u8; 25]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    1,
    I32_CODE,
    1,
    I32_CODE,
    FUNCTION_SECTION_CODE as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    CODE_SECTION_CODE as u8,
    20 & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
]);

impl StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTIONS_COUNT1_TEST_VTABLE);
        // Test Abort after the function count in the code section. The compiler tasks
        // execute before the abort.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTIONS_COUNT1_TEST_VTABLE);
        // Test Abort after the function count in the code section. The compiler tasks
        // execute before the abort.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTIONS_COUNT1_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1TestVtable {
        destroy: StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTIONS_COUNT1_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1TestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test Abort after the function count in the code section. The compiler tasks
/// do not execute before the abort.
pub unsafe fn run_stream_test_abort_after_functions_count2(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_ABORT_AFTER_FUNCTIONS_COUNT2_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_ABORT_AFTER_FUNCTIONS_COUNT2_BYTES.p()),
    );
    StreamingDecoder::abort(rt::scoped(StreamTester::stream(tester)).0.arrow());
    StreamTester::run_compiler_tasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test Abort after the function count in the code section. The compiler tasks
        // do not execute before the abort.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_after_functions_count2(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTIONS_COUNT2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_after_functions_count2_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTIONS_COUNT2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"AsyncTestAbortAfterFunctionsCount2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                938,
            ))
            .0,
            get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 938
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                938,
            ),
            UniquePtrStreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test>,
                        UniquePtrStreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test,
                    >(TestFactoryImpl::<
                        StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test,
                    >::new_streaming_compilation_test_async_test_abort_after_functions_count2_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test Abort after the function count in the code section. The compiler tasks
        // do not execute before the abort.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_after_functions_count2(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTIONS_COUNT2_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_after_functions_count2_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTIONS_COUNT2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestAbortAfterFunctionsCount2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 938)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 938), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 938), UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test>, UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test>::new_streaming_compilation_test_single_threaded_test_abort_after_functions_count2_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_STREAM_TEST_ABORT_AFTER_FUNCTIONS_COUNT2_BYTES: rt::Const<[u8; 25]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    1,
    I32_CODE,
    1,
    I32_CODE,
    FUNCTION_SECTION_CODE as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    CODE_SECTION_CODE as u8,
    20 & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
]);

impl StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTIONS_COUNT2_TEST_VTABLE);
        // Test Abort after the function count in the code section. The compiler tasks
        // do not execute before the abort.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTIONS_COUNT2_TEST_VTABLE);
        // Test Abort after the function count in the code section. The compiler tasks
        // do not execute before the abort.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTIONS_COUNT2_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2TestVtable {
        destroy: StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTIONS_COUNT2_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2TestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test Abort after some functions got compiled. The compiler tasks execute
/// before the abort.
pub unsafe fn run_stream_test_abort_after_function_got_compiled1(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [u32v_1_4!(), u32v_1_2!(), EXPR_LOCAL_GET as u8, 0, /* body */ EXPR_END as u8];
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED1_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED1_BYTES.p()),
    );
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::run_compiler_tasks(tester);
    StreamingDecoder::abort(rt::scoped(StreamTester::stream(tester)).0.arrow());
    StreamTester::run_compiler_tasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_after_function_got_compiled1(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED1_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_after_function_got_compiled1_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestAbortAfterFunctionGotCompiled1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 963)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 963), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 963), UniquePtrStreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test>, UniquePtrStreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test>::new_streaming_compilation_test_async_test_abort_after_function_got_compiled1_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_after_function_got_compiled1(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED1_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_after_function_got_compiled1_test_test_info()
{
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestAbortAfterFunctionGotCompiled1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 963)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 963), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 963), UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test>, UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test>::new_streaming_compilation_test_single_threaded_test_abort_after_function_got_compiled1_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_STREAM_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED1_BYTES: rt::Const<[u8; 25]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    1,
    I32_CODE,
    1,
    I32_CODE,
    FUNCTION_SECTION_CODE as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    CODE_SECTION_CODE as u8,
    20 & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
]);

impl StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED1_TEST_VTABLE);
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED1_TEST_VTABLE);
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED1_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1TestVtable {
        destroy: StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED1_TEST_VTABLE: rt::Const<
    (rt::VTable<StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1TestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1TestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test Abort after some functions got compiled. The compiler tasks execute
/// before the abort.
pub unsafe fn run_stream_test_abort_after_function_got_compiled2(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [u32v_1_4!(), u32v_1_2!(), EXPR_LOCAL_GET as u8, 0, /* body */ EXPR_END as u8];
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED2_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED2_BYTES.p()),
    );
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamingDecoder::abort(rt::scoped(StreamTester::stream(tester)).0.arrow());
    StreamTester::run_compiler_tasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_after_function_got_compiled2(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED2_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_after_function_got_compiled2_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestAbortAfterFunctionGotCompiled2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 997)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 997), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 997), UniquePtrStreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test>, UniquePtrStreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test>::new_streaming_compilation_test_async_test_abort_after_function_got_compiled2_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_after_function_got_compiled2(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED2_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_after_function_got_compiled2_test_test_info()
{
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestAbortAfterFunctionGotCompiled2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 997)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 997), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 997), UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test>, UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test>::new_streaming_compilation_test_single_threaded_test_abort_after_function_got_compiled2_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_STREAM_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED2_BYTES: rt::Const<[u8; 25]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    1,
    I32_CODE,
    1,
    I32_CODE,
    FUNCTION_SECTION_CODE as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    CODE_SECTION_CODE as u8,
    20 & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
]);

impl StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED2_TEST_VTABLE);
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED2_TEST_VTABLE);
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED2_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2TestVtable {
        destroy: StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED2_TEST_VTABLE: rt::Const<
    (rt::VTable<StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2TestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2TestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test Abort after all functions got compiled.
pub unsafe fn run_stream_test_abort_after_code_section1(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [
        /* body size */ 4 & (1u8 << 7).wrapping_sub(1),
        u32v_1_2!(),
        EXPR_LOCAL_GET as u8,
        0,
        /* body */ EXPR_END as u8,
    ];
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_ABORT_AFTER_CODE_SECTION1_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_ABORT_AFTER_CODE_SECTION1_BYTES.p()),
    );
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::run_compiler_tasks(tester);
    StreamingDecoder::abort(rt::scoped(StreamTester::stream(tester)).0.arrow());
    StreamTester::run_compiler_tasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterCodeSection1Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestAbortAfterCodeSection1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test Abort after all functions got compiled.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_after_code_section1(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_CODE_SECTION1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_after_code_section1_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_CODE_SECTION1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestAbortAfterCodeSection1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1029)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1029), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1029), UniquePtrStreamingCompilationTestAsyncTestAbortAfterCodeSection1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestAbortAfterCodeSection1Test>, UniquePtrStreamingCompilationTestAsyncTestAbortAfterCodeSection1Test>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAbortAfterCodeSection1Test>::new_streaming_compilation_test_async_test_abort_after_code_section1_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test Abort after all functions got compiled.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_after_code_section1(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_CODE_SECTION1_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_after_code_section1_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_CODE_SECTION1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestAbortAfterCodeSection1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1029)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1029), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1029), UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test>, UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test>::new_streaming_compilation_test_single_threaded_test_abort_after_code_section1_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_STREAM_TEST_ABORT_AFTER_CODE_SECTION1_BYTES: rt::Const<[u8; 25]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    1,
    I32_CODE,
    1,
    I32_CODE,
    FUNCTION_SECTION_CODE as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    CODE_SECTION_CODE as u8,
    ((1 + size_of::<[i8; 5]>() * 3) & ((1 << 7) - 1)) as u8,
    3 & ((1 << 7) - 1),
]);

impl StreamingCompilationTestAsyncTestAbortAfterCodeSection1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_CODE_SECTION1_TEST_VTABLE);
        // Test Abort after all functions got compiled.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_CODE_SECTION1_TEST_VTABLE);
        // Test Abort after all functions got compiled.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterCodeSection1TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterCodeSection1Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterCodeSection1Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterCodeSection1Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterCodeSection1Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterCodeSection1Test),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestAbortAfterCodeSection1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_CODE_SECTION1_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestAbortAfterCodeSection1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortAfterCodeSection1TestVtable {
        destroy: StreamingCompilationTestAsyncTestAbortAfterCodeSection1Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestAbortAfterCodeSection1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestAbortAfterCodeSection1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_CODE_SECTION1_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1TestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test Abort after all functions got compiled.
pub unsafe fn run_stream_test_abort_after_code_section2(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [
        /* body size */ 4 & (1u8 << 7).wrapping_sub(1),
        u32v_1_2!(),
        EXPR_LOCAL_GET as u8,
        0,
        /* body */ EXPR_END as u8,
    ];
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_ABORT_AFTER_CODE_SECTION2_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_ABORT_AFTER_CODE_SECTION2_BYTES.p()),
    );
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamingDecoder::abort(rt::scoped(StreamTester::stream(tester)).0.arrow());
    StreamTester::run_compiler_tasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterCodeSection2Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestAbortAfterCodeSection2Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test Abort after all functions got compiled.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_after_code_section2(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_CODE_SECTION2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_after_code_section2_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_CODE_SECTION2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestAbortAfterCodeSection2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1065)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1065), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1065), UniquePtrStreamingCompilationTestAsyncTestAbortAfterCodeSection2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestAbortAfterCodeSection2Test>, UniquePtrStreamingCompilationTestAsyncTestAbortAfterCodeSection2Test>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAbortAfterCodeSection2Test>::new_streaming_compilation_test_async_test_abort_after_code_section2_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test Abort after all functions got compiled.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_after_code_section2(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_CODE_SECTION2_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_after_code_section2_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_CODE_SECTION2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestAbortAfterCodeSection2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1065)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1065), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1065), UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test>, UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test>::new_streaming_compilation_test_single_threaded_test_abort_after_code_section2_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_STREAM_TEST_ABORT_AFTER_CODE_SECTION2_BYTES: rt::Const<[u8; 25]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    1,
    I32_CODE,
    1,
    I32_CODE,
    FUNCTION_SECTION_CODE as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    CODE_SECTION_CODE as u8,
    ((1 + size_of::<[i8; 5]>() * 3) & ((1 << 7) - 1)) as u8,
    3 & ((1 << 7) - 1),
]);

impl StreamingCompilationTestAsyncTestAbortAfterCodeSection2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_CODE_SECTION2_TEST_VTABLE);
        // Test Abort after all functions got compiled.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_CODE_SECTION2_TEST_VTABLE);
        // Test Abort after all functions got compiled.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterCodeSection2TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterCodeSection2Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterCodeSection2Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterCodeSection2Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterCodeSection2Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterCodeSection2Test),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestAbortAfterCodeSection2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_CODE_SECTION2_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestAbortAfterCodeSection2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortAfterCodeSection2TestVtable {
        destroy: StreamingCompilationTestAsyncTestAbortAfterCodeSection2Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestAbortAfterCodeSection2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestAbortAfterCodeSection2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_CODE_SECTION2_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2TestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_stream_test_abort_after_compilation_error1(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [u32v_1_4!(), u32v_1_2!(), EXPR_LOCAL_GET as u8, 0, /* body */ EXPR_END as u8];
    let mut invalid_code: [u8; 5] = [u32v_1_4!(), u32v_1_2!(), EXPR_I64_CONST as u8, 0, /* body */ EXPR_END as u8];
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_ABORT_AFTER_COMPILATION_ERROR1_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_ABORT_AFTER_COMPILATION_ERROR1_BYTES.p()),
    );
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::on_bytes_received(tester, &raw mut invalid_code as *const u8, arraysize!(invalid_code));
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::run_compiler_tasks(tester);
    StreamingDecoder::abort(rt::scoped(StreamTester::stream(tester)).0.arrow());
    StreamTester::run_compiler_tasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterCompilationError1Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestAbortAfterCompilationError1Test {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_after_compilation_error1(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_COMPILATION_ERROR1_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_after_compilation_error1_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_COMPILATION_ERROR1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestAbortAfterCompilationError1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1099)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1099), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1099), UniquePtrStreamingCompilationTestAsyncTestAbortAfterCompilationError1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestAbortAfterCompilationError1Test>, UniquePtrStreamingCompilationTestAsyncTestAbortAfterCompilationError1Test>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAbortAfterCompilationError1Test>::new_streaming_compilation_test_async_test_abort_after_compilation_error1_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_after_compilation_error1(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_COMPILATION_ERROR1_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_after_compilation_error1_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_COMPILATION_ERROR1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestAbortAfterCompilationError1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1099)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1099), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1099), UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test>, UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test>::new_streaming_compilation_test_single_threaded_test_abort_after_compilation_error1_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_STREAM_TEST_ABORT_AFTER_COMPILATION_ERROR1_BYTES: rt::Const<[u8; 25]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    1,
    I32_CODE,
    1,
    I32_CODE,
    FUNCTION_SECTION_CODE as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    CODE_SECTION_CODE as u8,
    ((1 + size_of::<[i8; 5]>() * 2 + size_of::<[i8; 5]>()) & ((1 << 7) - 1)) as u8,
    3 & ((1 << 7) - 1),
]);

impl StreamingCompilationTestAsyncTestAbortAfterCompilationError1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_COMPILATION_ERROR1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_COMPILATION_ERROR1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterCompilationError1TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterCompilationError1Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterCompilationError1Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterCompilationError1Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterCompilationError1Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterCompilationError1Test),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestAbortAfterCompilationError1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_COMPILATION_ERROR1_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestAbortAfterCompilationError1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortAfterCompilationError1TestVtable {
        destroy: StreamingCompilationTestAsyncTestAbortAfterCompilationError1Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestAbortAfterCompilationError1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestAbortAfterCompilationError1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_COMPILATION_ERROR1_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1TestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_stream_test_abort_after_compilation_error2(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [u32v_1_4!(), u32v_1_2!(), EXPR_LOCAL_GET as u8, 0, /* body */ EXPR_END as u8];
    let mut invalid_code: [u8; 5] = [u32v_1_4!(), u32v_1_2!(), EXPR_I64_CONST as u8, 0, /* body */ EXPR_END as u8];
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_ABORT_AFTER_COMPILATION_ERROR2_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_ABORT_AFTER_COMPILATION_ERROR2_BYTES.p()),
    );
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::on_bytes_received(tester, &raw mut invalid_code as *const u8, arraysize!(invalid_code));
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamingDecoder::abort(rt::scoped(StreamTester::stream(tester)).0.arrow());
    StreamTester::run_compiler_tasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterCompilationError2Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestAbortAfterCompilationError2Test {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_after_compilation_error2(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_COMPILATION_ERROR2_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_after_compilation_error2_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_COMPILATION_ERROR2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestAbortAfterCompilationError2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1141)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1141), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1141), UniquePtrStreamingCompilationTestAsyncTestAbortAfterCompilationError2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestAbortAfterCompilationError2Test>, UniquePtrStreamingCompilationTestAsyncTestAbortAfterCompilationError2Test>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAbortAfterCompilationError2Test>::new_streaming_compilation_test_async_test_abort_after_compilation_error2_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_abort_after_compilation_error2(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_COMPILATION_ERROR2_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_after_compilation_error2_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_COMPILATION_ERROR2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestAbortAfterCompilationError2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1141)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1141), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1141), UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test>, UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test>::new_streaming_compilation_test_single_threaded_test_abort_after_compilation_error2_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_STREAM_TEST_ABORT_AFTER_COMPILATION_ERROR2_BYTES: rt::Const<[u8; 25]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    1,
    I32_CODE,
    1,
    I32_CODE,
    FUNCTION_SECTION_CODE as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    CODE_SECTION_CODE as u8,
    ((1 + size_of::<[i8; 5]>() * 2 + size_of::<[i8; 5]>()) & ((1 << 7) - 1)) as u8,
    3 & ((1 << 7) - 1),
]);

impl StreamingCompilationTestAsyncTestAbortAfterCompilationError2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_COMPILATION_ERROR2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_COMPILATION_ERROR2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterCompilationError2TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterCompilationError2Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterCompilationError2Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterCompilationError2Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterCompilationError2Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestAbortAfterCompilationError2Test),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestAbortAfterCompilationError2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_COMPILATION_ERROR2_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestAbortAfterCompilationError2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortAfterCompilationError2TestVtable {
        destroy: StreamingCompilationTestAsyncTestAbortAfterCompilationError2Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestAbortAfterCompilationError2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestAbortAfterCompilationError2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_COMPILATION_ERROR2_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2TestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_stream_test_only_module_header(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_ONLY_MODULE_HEADER_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_ONLY_MODULE_HEADER_BYTES.p()),
    );
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_fulfilled(tester), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestOnlyModuleHeaderTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestOnlyModuleHeaderTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_only_module_header(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ONLY_MODULE_HEADER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_only_module_header_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ONLY_MODULE_HEADER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"AsyncTestOnlyModuleHeader".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1182,
            ))
            .0,
            get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1182
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1182,
            ),
            UniquePtrStreamingCompilationTestAsyncTestOnlyModuleHeaderTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<StreamingCompilationTestAsyncTestOnlyModuleHeaderTest>,
                    UniquePtrStreamingCompilationTestAsyncTestOnlyModuleHeaderTest,
                >(TestFactoryImpl::<
                    StreamingCompilationTestAsyncTestOnlyModuleHeaderTest,
                >::new_streaming_compilation_test_async_test_only_module_header_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_only_module_header(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ONLY_MODULE_HEADER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_only_module_header_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ONLY_MODULE_HEADER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SingleThreadedTestOnlyModuleHeader".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1182,
            ))
            .0,
            get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1182
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1182,
            ),
            UniquePtrStreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest>,
                        UniquePtrStreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest,
                    >(TestFactoryImpl::<
                        StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest,
                    >::new_streaming_compilation_test_single_threaded_test_only_module_header_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static RUN_STREAM_TEST_ONLY_MODULE_HEADER_BYTES: rt::Const<[u8; 8]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
]);

impl StreamingCompilationTestAsyncTestOnlyModuleHeaderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ONLY_MODULE_HEADER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ONLY_MODULE_HEADER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestOnlyModuleHeaderTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestOnlyModuleHeaderTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestOnlyModuleHeaderTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestOnlyModuleHeaderTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestOnlyModuleHeaderTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestOnlyModuleHeaderTest),
    pub setup:
        unsafe fn(*mut StreamingCompilationTestAsyncTestOnlyModuleHeaderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ONLY_MODULE_HEADER_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestOnlyModuleHeaderTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestOnlyModuleHeaderTestVtable {
        destroy: StreamingCompilationTestAsyncTestOnlyModuleHeaderTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestOnlyModuleHeaderTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestOnlyModuleHeaderTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ONLY_MODULE_HEADER_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_stream_test_module_with_zero_functions(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_MODULE_WITH_ZERO_FUNCTIONS_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_MODULE_WITH_ZERO_FUNCTIONS_BYTES.p()),
    );
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_fulfilled(tester), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_module_with_zero_functions(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_ZERO_FUNCTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_module_with_zero_functions_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_ZERO_FUNCTIONS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"AsyncTestModuleWithZeroFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1196,
            ))
            .0,
            get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1196
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1196,
            ),
            UniquePtrStreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest>,
                        UniquePtrStreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest,
                    >(TestFactoryImpl::<
                        StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest,
                    >::new_streaming_compilation_test_async_test_module_with_zero_functions_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_module_with_zero_functions(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_ZERO_FUNCTIONS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_module_with_zero_functions_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_ZERO_FUNCTIONS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestModuleWithZeroFunctions".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1196)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1196), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1196), UniquePtrStreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest>, UniquePtrStreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest>::new_streaming_compilation_test_single_threaded_test_module_with_zero_functions_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_STREAM_TEST_MODULE_WITH_ZERO_FUNCTIONS_BYTES: rt::Const<[u8; 17]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    1 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    FUNCTION_SECTION_CODE as u8,
    1 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    CODE_SECTION_CODE as u8,
    1 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
]);

impl StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_ZERO_FUNCTIONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_ZERO_FUNCTIONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_ZERO_FUNCTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTestVtable {
        destroy: StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_ZERO_FUNCTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_stream_test_module_with_multiple_functions(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [
        /* body size */ 4 & (1u8 << 7).wrapping_sub(1),
        u32v_1_2!(),
        EXPR_LOCAL_GET as u8,
        0,
        /* body */ EXPR_END as u8,
    ];
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_MODULE_WITH_MULTIPLE_FUNCTIONS_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_MODULE_WITH_MULTIPLE_FUNCTIONS_BYTES.p()),
    );
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::run_compiler_tasks(tester);
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_fulfilled(tester), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_module_with_multiple_functions(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_MULTIPLE_FUNCTIONS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_module_with_multiple_functions_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_MULTIPLE_FUNCTIONS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestModuleWithMultipleFunctions".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1218)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1218), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1218), UniquePtrStreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest>, UniquePtrStreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest>::new_streaming_compilation_test_async_test_module_with_multiple_functions_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_module_with_multiple_functions(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_MULTIPLE_FUNCTIONS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_module_with_multiple_functions_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_MULTIPLE_FUNCTIONS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestModuleWithMultipleFunctions".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1218)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1218), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1218), UniquePtrStreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest>, UniquePtrStreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest>::new_streaming_compilation_test_single_threaded_test_module_with_multiple_functions_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_STREAM_TEST_MODULE_WITH_MULTIPLE_FUNCTIONS_BYTES: rt::Const<[u8; 25]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    1,
    I32_CODE,
    1,
    I32_CODE,
    FUNCTION_SECTION_CODE as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    CODE_SECTION_CODE as u8,
    ((1 + size_of::<[i8; 5]>() * 3) & ((1 << 7) - 1)) as u8,
    3 & ((1 << 7) - 1),
]);

impl StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_MULTIPLE_FUNCTIONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_MULTIPLE_FUNCTIONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_MULTIPLE_FUNCTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTestVtable {
        destroy: StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_MULTIPLE_FUNCTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_stream_test_module_with_data_section(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [
        /* body size */ 4 & (1u8 << 7).wrapping_sub(1),
        u32v_1_2!(),
        EXPR_LOCAL_GET as u8,
        0,
        /* body */ EXPR_END as u8,
    ];
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_MODULE_WITH_DATA_SECTION_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_MODULE_WITH_DATA_SECTION_BYTES.p()),
    );
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::run_compiler_tasks(tester);
    StreamTester::on_bytes_received(tester, DATA_SECTION.p() as *const u8, rt::len(DATA_SECTION.p()));
    StreamTester::run_compiler_tasks(tester);
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_fulfilled(tester), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestModuleWithDataSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestModuleWithDataSectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_module_with_data_section(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_DATA_SECTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_module_with_data_section_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_DATA_SECTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestModuleWithDataSection".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1254)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1254), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1254), UniquePtrStreamingCompilationTestAsyncTestModuleWithDataSectionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestModuleWithDataSectionTest>, UniquePtrStreamingCompilationTestAsyncTestModuleWithDataSectionTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestModuleWithDataSectionTest>::new_streaming_compilation_test_async_test_module_with_data_section_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_module_with_data_section(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_DATA_SECTION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_module_with_data_section_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_DATA_SECTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestModuleWithDataSection".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1254)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1254), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1254), UniquePtrStreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest>, UniquePtrStreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest>::new_streaming_compilation_test_single_threaded_test_module_with_data_section_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_STREAM_TEST_MODULE_WITH_DATA_SECTION_BYTES: rt::Const<[u8; 25]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    1,
    I32_CODE,
    1,
    I32_CODE,
    FUNCTION_SECTION_CODE as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
    CODE_SECTION_CODE as u8,
    ((1 + size_of::<[i8; 5]>() * 3) & ((1 << 7) - 1)) as u8,
    3 & ((1 << 7) - 1),
]);

pub static DATA_SECTION: rt::Const<[u8; 3]> =
    rt::Const::new([DATA_SECTION_CODE as u8, 1 & ((1 << 7) - 1), 0 & ((1 << 7) - 1)]);

impl StreamingCompilationTestAsyncTestModuleWithDataSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_DATA_SECTION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_DATA_SECTION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestModuleWithDataSectionTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithDataSectionTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithDataSectionTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithDataSectionTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithDataSectionTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithDataSectionTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestModuleWithDataSectionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_DATA_SECTION_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestModuleWithDataSectionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestModuleWithDataSectionTestVtable {
        destroy: StreamingCompilationTestAsyncTestModuleWithDataSectionTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestModuleWithDataSectionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestModuleWithDataSectionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_DATA_SECTION_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test that all bytes arrive before doing any compilation. finish_stream is
/// called immediately.
pub unsafe fn run_stream_test_module_with_imported_function(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut buffer = ZoneBuffer::new(StreamTester::zone(tester), ZoneBuffer::INITIAL_SIZE);
    let sigs = rt::room!(TestSignatures);
    rt::object!(builder = WasmModuleBuilder::construct(StreamTester::zone(tester)));
    WasmModuleBuilder::add_import_function_sig(
        builder,
        string_view::of(c"Test"),
        TestSignatures::i_iii(),
        string_view::new(),
        false,
        ImportEncoding::Regular,
    );
    let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_iii());
    WasmFunctionBuilder::emit_code(f, initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_END as u8]));
    WasmModuleBuilder::write_to(builder, &raw mut buffer);
    StreamTester::on_bytes_received(
        tester,
        ZoneBuffer::begin(&raw const buffer),
        rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize,
    );
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_fulfilled(tester), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestModuleWithImportedFunctionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestModuleWithImportedFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called immediately.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_module_with_imported_function(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_IMPORTED_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_module_with_imported_function_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_IMPORTED_FUNCTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"AsyncTestModuleWithImportedFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1298,
            ))
            .0,
            get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1298
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1298,
            ),
            UniquePtrStreamingCompilationTestAsyncTestModuleWithImportedFunctionTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<StreamingCompilationTestAsyncTestModuleWithImportedFunctionTest>,
                        UniquePtrStreamingCompilationTestAsyncTestModuleWithImportedFunctionTest,
                    >(TestFactoryImpl::<
                        StreamingCompilationTestAsyncTestModuleWithImportedFunctionTest,
                    >::new_streaming_compilation_test_async_test_module_with_imported_function_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called immediately.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_module_with_imported_function(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_IMPORTED_FUNCTION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_module_with_imported_function_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_IMPORTED_FUNCTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestModuleWithImportedFunction".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1298)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1298), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1298), UniquePtrStreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest>, UniquePtrStreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest>::new_streaming_compilation_test_single_threaded_test_module_with_imported_function_test())).0) as *mut TestFactoryBase)
    };
}

impl StreamingCompilationTestAsyncTestModuleWithImportedFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_IMPORTED_FUNCTION_TEST_VTABLE);
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called immediately.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_IMPORTED_FUNCTION_TEST_VTABLE);
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called immediately.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestModuleWithImportedFunctionTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithImportedFunctionTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithImportedFunctionTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithImportedFunctionTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithImportedFunctionTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithImportedFunctionTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestModuleWithImportedFunctionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_IMPORTED_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestModuleWithImportedFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestModuleWithImportedFunctionTestVtable {
        destroy: StreamingCompilationTestAsyncTestModuleWithImportedFunctionTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestModuleWithImportedFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestModuleWithImportedFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_IMPORTED_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_stream_test_incremental_caching(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(scope_wasm_tier_up = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_tier_up, false));
    let threshold: i32 = 10; // 10 bytes
    rt::object!(
        caching_threshold = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_caching_threshold, threshold)
    );
    rt::object!(
        caching_hard_threshold =
            FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_caching_hard_threshold, threshold)
    );
    rt::object!(tester = StreamTester::construct(isolate));
    let mut call_cache_counter: i32 = 0;
    {
        rt::temp!(t, shared_ptr<StreamingDecoder>);
        rt::temp!(t_2, function<*const __policy_storage, *const shared_ptr<NativeModule>>);
        *t.p() = StreamTester::stream(tester);
        StreamingDecoder::set_more_functions_can_be_serialized_callback((*t.live()).arrow(), {
            function::<*const __policy_storage, *const shared_ptr<NativeModule>>::construct::<
                RunStreamTestIncrementalCachingClosure,
            >(
                t_2.p(), RunStreamTestIncrementalCachingClosure { call_cache_counter: &raw mut call_cache_counter }
            );
            t_2.live()
        });
    }
    let mut buffer = ZoneBuffer::new(StreamTester::zone(tester), ZoneBuffer::INITIAL_SIZE);
    let sigs = rt::room!(TestSignatures);
    rt::object!(builder = WasmModuleBuilder::construct(StreamTester::zone(tester)));
    WasmModuleBuilder::add_memory(builder, 1);
    let mut function_names: [string_view; 3] = [string_view::of(c"f0"), string_view::of(c"f1"), string_view::of(c"f2")];
    for i in 0..3i32 {
        let f = WasmModuleBuilder::add_function(builder, TestSignatures::v_v());
        let mut store_mem: [u8; 20] = [
            EXPR_I32_CONST as u8,
            (52 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0x1234i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0x1234i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0x1234i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0x1234i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I64_CONST as u8,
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
            load_store_opcode_of(MachineType::Int64(), true) as u8,
            0,
            0,
        ];
        let store_length: u32 = 20;
        let _cmp = cmp_eq_impl_u32(store_length, arraysize!(store_mem));
        rt::check!(_cmp, v8_fatal, c"kStoreLength == (sizeof(ArraySizeHelper(store_mem)))");
        // Produce a store {threshold} many times to reach the caching threshold.
        let code_length: u32 = 20 * 10 + 1;
        rt::local!(code, [u8; 201]);
        for j in 0..threshold {
            rt::memcpy_inline(
                (code as *mut u8).offset((j as u32 * store_length) as isize) as *mut rt::c_void,
                &raw mut store_mem as *const rt::c_void,
                store_length as usize,
            );
        }
        (*code)[(20u32 * 10 + 1 - 1) as usize] = EXPR_END as u8;
        WasmFunctionBuilder::emit_code_str(f, code as *const u8, code_length);
        WasmModuleBuilder::add_export(builder, *(&raw mut function_names as *mut string_view).offset(i as isize), f);
    }
    WasmModuleBuilder::write_to(builder, &raw mut buffer);
    StreamTester::on_bytes_received(
        tester,
        ZoneBuffer::begin(&raw const buffer),
        rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize,
    );
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_fulfilled(tester), c"tester.IsPromiseFulfilled()");
    &mut rt::scoped(StreamTester::native_module(tester)).0 as *mut CppGCManagedPtr<NativeModule>;
    let i_isolate = isolate as *mut isolate::Isolate;
    let instance: Handle<WasmInstanceObject>;
    {
        let script = WasmEngine::get_or_create_script(
            get_wasm_engine(),
            i_isolate,
            &rt::scoped(CppGCManagedPtr::<NativeModule>::as_shared_ptr_move(
                &mut rt::scoped(StreamTester::native_module(tester)).0,
            ))
            .0,
            *NO_SOURCE_URL.p(),
        );
        let module_object = WasmModuleObject::make(i_isolate, script, MaybeDirectHandle::<Map>::new());
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(i_isolate, c"Instantiation".as_ptr()));
        // We instantiated before, so the second instantiation must also succeed:
        instance = indirect_handle_with_isolate::<WasmInstanceObject>(
            WasmEngine::sync_instantiate(
                get_wasm_engine(),
                i_isolate,
                &raw mut thrower,
                module_object,
                MaybeDirectHandle::<JSReceiver>::new(),
                MaybeDirectHandle::<Map>::new(),
            )
            .to_handle_checked(),
            i_isolate,
        );
        check!(!ErrorThrower::error(&raw const thrower), c"!thrower.error()");
        rt::object!(code_scope = WasmCodeRefScope::construct());
        rt::scoped!(CppGCManagedPtr<NativeModule>, module = StreamTester::native_module(tester));
        check!(
            NativeModule::get_code(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module), 0).is_null()
                || WasmCode::is_liftoff(NativeModule::get_code(
                    CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module),
                    0
                )),
            c"module->GetCode(0) == nullptr || module->GetCode(0)->is_liftoff()"
        );
        check!(
            NativeModule::get_code(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module), 1).is_null()
                || WasmCode::is_liftoff(NativeModule::get_code(
                    CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module),
                    1
                )),
            c"module->GetCode(1) == nullptr || module->GetCode(1)->is_liftoff()"
        );
        check!(
            NativeModule::get_code(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module), 2).is_null()
                || WasmCode::is_liftoff(NativeModule::get_code(
                    CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module),
                    2
                )),
            c"module->GetCode(2) == nullptr || module->GetCode(2)->is_liftoff()"
        );
        // No TurboFan compilation happened yet, and therefore no call to the cache.
        check_eq!(0, call_cache_counter, c"0 == call_cache_counter");
        trigger_tier_up(
            i_isolate,
            WasmInstanceObject::trusted_data(
                instance.arrow().arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(i_isolate),
            ),
            0,
        );
    }
    StreamTester::run_compiler_tasks(tester);
    let serialized_size: usize;
    {
        rt::object!(code_scope = WasmCodeRefScope::construct());
        rt::scoped!(CppGCManagedPtr<NativeModule>, module = StreamTester::native_module(tester));
        check!(
            !WasmCode::is_liftoff(NativeModule::get_code(
                CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module),
                0
            )),
            c"!module->GetCode(0)->is_liftoff()"
        );
        check!(
            NativeModule::get_code(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module), 1).is_null()
                || WasmCode::is_liftoff(NativeModule::get_code(
                    CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module),
                    1
                )),
            c"module->GetCode(1) == nullptr || module->GetCode(1)->is_liftoff()"
        );
        check!(
            NativeModule::get_code(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module), 2).is_null()
                || WasmCode::is_liftoff(NativeModule::get_code(
                    CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module),
                    2
                )),
            c"module->GetCode(2) == nullptr || module->GetCode(2)->is_liftoff()"
        );
        check_eq!(1, call_cache_counter, c"1 == call_cache_counter");
        {
            rt::object!(
                serializer = WasmSerializer::construct(CppGCManagedPtr::<NativeModule>::raw(
                    &mut rt::scoped(StreamTester::native_module(tester)).0
                ))
            );
            serialized_size = WasmSerializer::get_serialized_native_module_size(serializer);
        }
        trigger_tier_up(
            i_isolate,
            WasmInstanceObject::trusted_data(
                instance.arrow().arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(i_isolate),
            ),
            1,
        );
    }
    StreamTester::run_compiler_tasks(tester);
    {
        rt::object!(code_scope = WasmCodeRefScope::construct());
        rt::scoped!(CppGCManagedPtr<NativeModule>, module = StreamTester::native_module(tester));
        check!(
            !WasmCode::is_liftoff(NativeModule::get_code(
                CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module),
                0
            )),
            c"!module->GetCode(0)->is_liftoff()"
        );
        check!(
            !WasmCode::is_liftoff(NativeModule::get_code(
                CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module),
                1
            )),
            c"!module->GetCode(1)->is_liftoff()"
        );
        check!(
            NativeModule::get_code(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module), 2).is_null()
                || WasmCode::is_liftoff(NativeModule::get_code(
                    CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module),
                    2
                )),
            c"module->GetCode(2) == nullptr || module->GetCode(2)->is_liftoff()"
        );
        check_eq!(2, call_cache_counter, c"2 == call_cache_counter");
        {
            rt::object!(
                serializer = WasmSerializer::construct(CppGCManagedPtr::<NativeModule>::raw(
                    &mut rt::scoped(StreamTester::native_module(tester)).0
                ))
            );
            check_lt_3!(
                serialized_size,
                WasmSerializer::get_serialized_native_module_size(serializer),
                c"serialized_size < serializer.GetSerializedNativeModuleSize()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestIncrementalCachingTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestIncrementalCachingTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_incremental_caching(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_INCREMENTAL_CACHING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_incremental_caching_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_INCREMENTAL_CACHING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"AsyncTestIncrementalCaching".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1318,
            ))
            .0,
            get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1318
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1318,
            ),
            UniquePtrStreamingCompilationTestAsyncTestIncrementalCachingTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<StreamingCompilationTestAsyncTestIncrementalCachingTest>,
                    UniquePtrStreamingCompilationTestAsyncTestIncrementalCachingTest,
                >(TestFactoryImpl::<
                    StreamingCompilationTestAsyncTestIncrementalCachingTest,
                >::new_streaming_compilation_test_async_test_incremental_caching_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestIncrementalCachingTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestIncrementalCachingTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_incremental_caching(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_INCREMENTAL_CACHING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_incremental_caching_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_INCREMENTAL_CACHING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SingleThreadedTestIncrementalCaching".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1318,
            ))
            .0,
            get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1318
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1318,
            ),
            UniquePtrStreamingCompilationTestSingleThreadedTestIncrementalCachingTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<StreamingCompilationTestSingleThreadedTestIncrementalCachingTest>,
                        UniquePtrStreamingCompilationTestSingleThreadedTestIncrementalCachingTest,
                    >(TestFactoryImpl::<
                        StreamingCompilationTestSingleThreadedTestIncrementalCachingTest,
                    >::new_streaming_compilation_test_single_threaded_test_incremental_caching_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStreamTestIncrementalCachingClosure {
    pub call_cache_counter: *mut i32,
}

impl RunStreamTestIncrementalCachingClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, native_module: *const shared_ptr<NativeModule>) {
        *(*this).call_cache_counter = (*(*this).call_cache_counter).wrapping_add(1);
    }
}

pub static NO_SOURCE_URL: rt::Const<string_view> =
    rt::Const::new(string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData });

impl StreamingCompilationTestAsyncTestIncrementalCachingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_INCREMENTAL_CACHING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestIncrementalCachingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_INCREMENTAL_CACHING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestIncrementalCachingTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestIncrementalCachingTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestIncrementalCachingTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestIncrementalCachingTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestIncrementalCachingTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestIncrementalCachingTest),
    pub setup:
        unsafe fn(*mut StreamingCompilationTestAsyncTestIncrementalCachingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_INCREMENTAL_CACHING_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestIncrementalCachingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestIncrementalCachingTestVtable {
        destroy: StreamingCompilationTestAsyncTestIncrementalCachingTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestIncrementalCachingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestIncrementalCachingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestIncrementalCachingTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestIncrementalCachingTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestIncrementalCachingTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestIncrementalCachingTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestIncrementalCachingTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestIncrementalCachingTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestIncrementalCachingTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_INCREMENTAL_CACHING_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestIncrementalCachingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestIncrementalCachingTestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestIncrementalCachingTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestIncrementalCachingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestIncrementalCachingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(RunStreamTestIncrementalCachingClosure as CallWithArgs<*const shared_ptr<NativeModule>, ()>: call(this: *const Self, native_module: *const shared_ptr<NativeModule>) = Self::call);

pub unsafe fn run_stream_test_module_with_error_after_data_section(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_MODULE_WITH_ERROR_AFTER_DATA_SECTION_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_MODULE_WITH_ERROR_AFTER_DATA_SECTION_BYTES.p()),
    );
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_rejected(tester), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_module_with_error_after_data_section(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_ERROR_AFTER_DATA_SECTION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_module_with_error_after_data_section_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_ERROR_AFTER_DATA_SECTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestModuleWithErrorAfterDataSection".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1420)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1420), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1420), UniquePtrStreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest>, UniquePtrStreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest>::new_streaming_compilation_test_async_test_module_with_error_after_data_section_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_module_with_error_after_data_section(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_ERROR_AFTER_DATA_SECTION_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_module_with_error_after_data_section_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_ERROR_AFTER_DATA_SECTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestModuleWithErrorAfterDataSection".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1420)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1420), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1420), UniquePtrStreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest>, UniquePtrStreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest>::new_streaming_compilation_test_single_threaded_test_module_with_error_after_data_section_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_STREAM_TEST_MODULE_WITH_ERROR_AFTER_DATA_SECTION_BYTES: rt::Const<[u8; 33]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    1,
    I32_CODE,
    1,
    I32_CODE,
    FUNCTION_SECTION_CODE as u8,
    2 & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    0,
    CODE_SECTION_CODE as u8,
    6 & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    4 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    EXPR_LOCAL_GET as u8,
    0,
    EXPR_END as u8,
    DATA_SECTION_CODE as u8,
    1 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    UNKNOWN_SECTION_CODE as u8,
    1 & ((1 << 7) - 1),
]);

impl StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_ERROR_AFTER_DATA_SECTION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_ERROR_AFTER_DATA_SECTION_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_ERROR_AFTER_DATA_SECTION_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTestVtable {
        destroy: StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_ERROR_AFTER_DATA_SECTION_TEST_VTABLE: rt::Const<
    (rt::VTable<StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test that cached bytes work.
pub unsafe fn run_stream_test_deserialization_bypasses_compilation(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    let wire_bytes = get_valid_module_bytes(StreamTester::zone(tester));
    let mut module_bytes = get_valid_compiled_module_bytes(isolate, StreamTester::zone(tester), wire_bytes);
    StreamTester::set_has_compiled_module_bytes(tester);
    StreamTester::on_bytes_received(
        tester,
        ZoneBuffer::begin(&raw const wire_bytes),
        ZoneBuffer::size(&raw const wire_bytes),
    );
    StreamTester::finish_stream_with_cached_module_bytes(
        tester,
        vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>(&raw mut module_bytes).to_u8_vector(),
    );
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_fulfilled(tester), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that cached bytes work.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_deserialization_bypasses_compilation(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_DESERIALIZATION_BYPASSES_COMPILATION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_deserialization_bypasses_compilation_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_DESERIALIZATION_BYPASSES_COMPILATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestDeserializationBypassesCompilation".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1455)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1455), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1455), UniquePtrStreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest>, UniquePtrStreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest>::new_streaming_compilation_test_async_test_deserialization_bypasses_compilation_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that cached bytes work.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_deserialization_bypasses_compilation(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESERIALIZATION_BYPASSES_COMPILATION_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_deserialization_bypasses_compilation_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESERIALIZATION_BYPASSES_COMPILATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestDeserializationBypassesCompilation".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1455)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1455), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1455), UniquePtrStreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest>, UniquePtrStreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest>::new_streaming_compilation_test_single_threaded_test_deserialization_bypasses_compilation_test())).0) as *mut TestFactoryBase)
    };
}

impl StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_DESERIALIZATION_BYPASSES_COMPILATION_TEST_VTABLE);
        // Test that cached bytes work.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESERIALIZATION_BYPASSES_COMPILATION_TEST_VTABLE
        );
        // Test that cached bytes work.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_DESERIALIZATION_BYPASSES_COMPILATION_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTestVtable {
        destroy: StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESERIALIZATION_BYPASSES_COMPILATION_TEST_VTABLE: rt::Const<
    (rt::VTable<StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test that bad cached bytes don't cause compilation of wire bytes to fail.
pub unsafe fn run_stream_test_deserialization_fails(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    let wire_bytes = get_valid_module_bytes(StreamTester::zone(tester));
    let mut module_bytes = get_valid_compiled_module_bytes(isolate, StreamTester::zone(tester), wire_bytes);
    // corrupt header
    let first_byte = *ZoneBuffer::begin(&raw const module_bytes);
    ZoneBuffer::patch_u8(&raw mut module_bytes, 0, first_byte.wrapping_add(1));
    StreamTester::set_has_compiled_module_bytes(tester);
    StreamTester::on_bytes_received(
        tester,
        ZoneBuffer::begin(&raw const wire_bytes),
        ZoneBuffer::size(&raw const wire_bytes),
    );
    StreamTester::finish_stream_with_cached_module_bytes(
        tester,
        vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>(&raw mut module_bytes).to_u8_vector(),
    );
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_fulfilled(tester), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestDeserializationFailsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestDeserializationFailsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that bad cached bytes don't cause compilation of wire bytes to fail.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_deserialization_fails(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_DESERIALIZATION_FAILS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_deserialization_fails_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_DESERIALIZATION_FAILS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestDeserializationFails".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1470)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1470), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1470), UniquePtrStreamingCompilationTestAsyncTestDeserializationFailsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestDeserializationFailsTest>, UniquePtrStreamingCompilationTestAsyncTestDeserializationFailsTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestDeserializationFailsTest>::new_streaming_compilation_test_async_test_deserialization_fails_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestDeserializationFailsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestDeserializationFailsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that bad cached bytes don't cause compilation of wire bytes to fail.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_deserialization_fails(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESERIALIZATION_FAILS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_deserialization_fails_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESERIALIZATION_FAILS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestDeserializationFails".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1470)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1470), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1470), UniquePtrStreamingCompilationTestSingleThreadedTestDeserializationFailsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestDeserializationFailsTest>, UniquePtrStreamingCompilationTestSingleThreadedTestDeserializationFailsTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestDeserializationFailsTest>::new_streaming_compilation_test_single_threaded_test_deserialization_fails_test())).0) as *mut TestFactoryBase)
    };
}

impl StreamingCompilationTestAsyncTestDeserializationFailsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_DESERIALIZATION_FAILS_TEST_VTABLE);
        // Test that bad cached bytes don't cause compilation of wire bytes to fail.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestDeserializationFailsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESERIALIZATION_FAILS_TEST_VTABLE);
        // Test that bad cached bytes don't cause compilation of wire bytes to fail.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestDeserializationFailsTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestDeserializationFailsTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestDeserializationFailsTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestDeserializationFailsTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestDeserializationFailsTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestDeserializationFailsTest),
    pub setup:
        unsafe fn(*mut StreamingCompilationTestAsyncTestDeserializationFailsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_DESERIALIZATION_FAILS_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestDeserializationFailsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestDeserializationFailsTestVtable {
        destroy: StreamingCompilationTestAsyncTestDeserializationFailsTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestDeserializationFailsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestDeserializationFailsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestDeserializationFailsTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestDeserializationFailsTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestDeserializationFailsTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestDeserializationFailsTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestDeserializationFailsTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestDeserializationFailsTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestDeserializationFailsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESERIALIZATION_FAILS_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestDeserializationFailsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestDeserializationFailsTestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestDeserializationFailsTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestDeserializationFailsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestDeserializationFailsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test that a non-empty function section with a missing code section fails.
pub unsafe fn run_stream_test_function_section_without_code_section(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_FUNCTION_SECTION_WITHOUT_CODE_SECTION_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_FUNCTION_SECTION_WITHOUT_CODE_SECTION_BYTES.p()),
    );
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_rejected(tester), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that a non-empty function section with a missing code section fails.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_function_section_without_code_section(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_FUNCTION_SECTION_WITHOUT_CODE_SECTION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_function_section_without_code_section_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_FUNCTION_SECTION_WITHOUT_CODE_SECTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestFunctionSectionWithoutCodeSection".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1488)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1488), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1488), UniquePtrStreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest>, UniquePtrStreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest>::new_streaming_compilation_test_async_test_function_section_without_code_section_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that a non-empty function section with a missing code section fails.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_function_section_without_code_section(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_FUNCTION_SECTION_WITHOUT_CODE_SECTION_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_function_section_without_code_section_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_FUNCTION_SECTION_WITHOUT_CODE_SECTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestFunctionSectionWithoutCodeSection".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1488)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1488), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1488), UniquePtrStreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest>, UniquePtrStreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest>::new_streaming_compilation_test_single_threaded_test_function_section_without_code_section_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_STREAM_TEST_FUNCTION_SECTION_WITHOUT_CODE_SECTION_BYTES: rt::Const<[u8; 22]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    1,
    I32_CODE,
    1,
    I32_CODE,
    FUNCTION_SECTION_CODE as u8,
    (1 + 3) & ((1 << 7) - 1),
    3 & ((1 << 7) - 1),
    0,
    0,
    0,
]);

impl StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_FUNCTION_SECTION_WITHOUT_CODE_SECTION_TEST_VTABLE);
        // Test that a non-empty function section with a missing code section fails.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_FUNCTION_SECTION_WITHOUT_CODE_SECTION_TEST_VTABLE
        );
        // Test that a non-empty function section with a missing code section fails.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_FUNCTION_SECTION_WITHOUT_CODE_SECTION_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTestVtable {
        destroy: StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_FUNCTION_SECTION_WITHOUT_CODE_SECTION_TEST_VTABLE:
    rt::Const<(rt::VTable<StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTestVtable {
            destroy: StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest::destroy,
            delete: |p0| unsafe {
                StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
            test_body: StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn run_stream_test_more_functions_can_be_serialized_callback(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    // The "more functions can be serialized" callback will only be triggered with
    // dynamic tiering, so skip this test if dynamic tiering is disabled.
    if !V8_FLAGS.wasm_dynamic_tiering.to_bool() {
        return;
    }
    // Reduce the caching threshold to 10 bytes so that our three small functions
    // trigger caching.
    rt::object!(caching_threshold = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_caching_threshold, 10));
    rt::object!(
        caching_hard_threshold = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_caching_hard_threshold, 10)
    );
    rt::object!(tester = StreamTester::construct(isolate));
    let mut callback_called = false;
    {
        rt::temp!(t, shared_ptr<StreamingDecoder>);
        rt::temp!(t_2, function<*const __policy_storage, *const shared_ptr<NativeModule>>);
        *t.p() = StreamTester::stream(tester);
        StreamingDecoder::set_more_functions_can_be_serialized_callback((*t.live()).arrow(), {
            function::<*const __policy_storage, *const shared_ptr<NativeModule>>::construct::<
                RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure,
            >(
                t_2.p(),
                RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure { callback_called: &raw mut callback_called },
            );
            t_2.live()
        });
    }
    let mut code: [u8; 5] = [/* body */ 4, u32v_1_2!(), EXPR_LOCAL_GET as u8, 0, EXPR_END as u8];
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_BYTES.p()),
    );
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_fulfilled(tester), c"tester.IsPromiseFulfilled()");
    // Continue executing functions (eventually triggering tier-up) until the
    // callback is called at least once.
    let i_isolate = isolate as *mut isolate::Isolate;
    rt::scoped!(VectorWasmExportedFunction, exported_functions = VectorWasmExportedFunction::new());
    {
        rt::scoped!(
            ErrorThrower,
            thrower = ErrorThrower::new(i_isolate, c"TestMoreFunctionsCanBeSerializedCallback".as_ptr())
        );
        let instance = WasmEngine::sync_instantiate(
            get_wasm_engine(),
            i_isolate,
            &raw mut thrower,
            StreamTester::module_object(tester),
            MaybeDirectHandle::<JSReceiver>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
        .to_handle_checked();
        check!(!ErrorThrower::error(&raw const thrower), c"!thrower.error()");
        {
            let mut t = rt::room!([*const i8; 3]);
            *(&raw mut t as *mut *const i8) = c"a".as_ptr();
            *(&raw mut t as *mut *const i8).add(1) = c"b".as_ptr();
            *(&raw mut t as *mut *const i8).add(2) = c"c".as_ptr();
            let range = initializer_list::<*const i8>::of(&raw mut t);
            for function_name in rt::values(range.begin(), range.end()) {
                VectorWasmExportedFunction::push_back_move(
                    &raw mut exported_functions,
                    indirect_handle_with_isolate::<WasmExportedFunction>(
                        get_exported_function(i_isolate, instance, function_name).to_handle_checked(),
                        i_isolate,
                    ),
                );
            }
        }
    }
    // If Liftoff is enabled, then the callback should only be called after
    // tiering up.
    rt::check!(!V8_FLAGS.liftoff.to_bool() || !callback_called, v8_fatal, c"v8_flags.liftoff implies !callback_called");
    while !callback_called {
        let mut begin = VectorWasmExportedFunction::begin_mut(&raw mut exported_functions);
        let end = VectorWasmExportedFunction::end_mut(&raw mut exported_functions);
        while !eq_wrap_iter::<Handle<WasmExportedFunction>>(begin, end) {
            let exported_function = DirectHandle::<WasmExportedFunction>::from_handle(*begin.deref());
            Execution::call(
                i_isolate,
                DirectHandle::<Object>::from_direct_handle_wasm_exported_function(exported_function),
                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                    isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                )),
                ConstVector::<DirectHandle<Object>>::new(),
            )
            .check();
            __wrap_iter::<*mut Handle<WasmExportedFunction>>::inc(&raw mut begin);
        }
        StreamTester::run_compiler_tasks(tester);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_more_functions_can_be_serialized_callback(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_more_functions_can_be_serialized_callback_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestMoreFunctionsCanBeSerializedCallback".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1513)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1513), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1513), UniquePtrStreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest>, UniquePtrStreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest>::new_streaming_compilation_test_async_test_more_functions_can_be_serialized_callback_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_more_functions_can_be_serialized_callback(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_more_functions_can_be_serialized_callback_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestMoreFunctionsCanBeSerializedCallback".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1513)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1513), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1513), UniquePtrStreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest>, UniquePtrStreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest>::new_streaming_compilation_test_single_threaded_test_more_functions_can_be_serialized_callback_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure {
    pub callback_called: *mut bool,
}

impl RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut module: shared_ptr<NativeModule>) {
        let _module = rt::guard(&raw mut module);
        *(*this).callback_called = true;
    }
}

pub static RUN_STREAM_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_BYTES: rt::Const<[u8; 40]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    6,
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    1,
    I32_CODE,
    1,
    I32_CODE,
    FUNCTION_SECTION_CODE as u8,
    4,
    3 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    EXPORT_SECTION_CODE as u8,
    13,
    3 & ((1 << 7) - 1),
    1,
    b'a',
    EXTERNAL_FUNCTION,
    0 & ((1 << 7) - 1),
    1,
    b'b',
    EXTERNAL_FUNCTION,
    1 & ((1 << 7) - 1),
    1,
    b'c',
    EXTERNAL_FUNCTION,
    2 & ((1 << 7) - 1),
    CODE_SECTION_CODE as u8,
    ((1 + size_of::<[i8; 5]>() * 3) & ((1 << 7) - 1)) as u8,
    3 & ((1 << 7) - 1),
]);

impl StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTestVtable {
        destroy: StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_TEST_VTABLE:
    rt::Const<(rt::VTable<StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTestVtable {
            destroy: StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest::destroy,
            delete: |p0| unsafe {
                StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
            test_body: StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

rt::forward!(RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure as CallWithModule: call(this: *const Self, module: shared_ptr<NativeModule>) = Self::call);

pub unsafe fn run_stream_test_more_functions_can_be_serialized_callback_with_timeout(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    // The "more functions can be serialized" callback will only be triggered with
    // dynamic tiering, so skip this test if dynamic tiering is disabled.
    if !V8_FLAGS.wasm_dynamic_tiering.to_bool() {
        return;
    }
    // Reduce the caching threshold to 10 bytes so that our three small functions
    // trigger caching.
    rt::object!(caching_threshold = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_caching_threshold, 10));
    rt::object!(
        caching_hard_threshold = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_caching_hard_threshold, 10)
    );
    // Set the caching timeout to 10ms.
    let caching_timeout_ms: i32 = 10;
    rt::object!(
        caching_timeout =
            FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_caching_timeout_ms, caching_timeout_ms)
    );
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
    rt::object!(caching_was_triggered = Semaphore::construct(0));
    rt::object!(tester = StreamTester::construct(isolate));
    let mut last_time_callback_was_called = TimeTicks::new();
    {
        rt::temp!(t, shared_ptr<StreamingDecoder>);
        rt::temp!(t_2, function<*const __policy_storage, *const shared_ptr<NativeModule>>);
        *t.p() = StreamTester::stream(tester);
        StreamingDecoder::set_more_functions_can_be_serialized_callback((*t.live()).arrow(), {
            function::<*const __policy_storage, *const shared_ptr<NativeModule>>::construct::<
                RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure,
            >(
                t_2.p(),
                RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure {
                    last_time_callback_was_called: &raw mut last_time_callback_was_called,
                    caching_was_triggered,
                },
            );
            t_2.live()
        });
    }
    // This is used when waiting for the semaphore to be signalled. We need to
    // continue running compiler tasks while waiting.
    let wait_for_caching = move |ms: i32| -> bool {
        let one_ms = TimeDelta { delta: 1000 };
        for _ in 0..ms {
            if Semaphore::wait_for(caching_was_triggered, &raw const one_ms) {
                return true;
            }
            StreamTester::run_compiler_tasks(tester);
        }
        false
    };
    let mut code: [u8; 5] = [/* body */ 4, u32v_1_2!(), EXPR_LOCAL_GET as u8, 0, EXPR_END as u8];
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_WITH_TIMEOUT_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_WITH_TIMEOUT_BYTES.p()),
    );
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_fulfilled(tester), c"tester.IsPromiseFulfilled()");
    let i_isolate = isolate as *mut isolate::Isolate;
    let instance: Handle<WasmInstanceObject>;
    {
        // Create an instance.
        rt::scoped!(
            ErrorThrower,
            thrower = ErrorThrower::new(i_isolate, c"TestMoreFunctionsCanBeSerializedCallback".as_ptr())
        );
        instance = indirect_handle_with_isolate::<WasmInstanceObject>(
            WasmEngine::sync_instantiate(
                get_wasm_engine(),
                i_isolate,
                &raw mut thrower,
                StreamTester::module_object(tester),
                MaybeDirectHandle::<JSReceiver>::new(),
                MaybeDirectHandle::<Map>::new(),
            )
            .to_handle_checked(),
            i_isolate,
        );
        check!(!ErrorThrower::error(&raw const thrower), c"!thrower.error()");
        // Execute the first function 100 times (which triggers tier-up and hence
        // caching).
        let func_a =
            get_exported_function(i_isolate, DirectHandle::<WasmInstanceObject>::from_handle(instance), c"a".as_ptr())
                .to_handle_checked();
        let receiver = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
        ));
        for _ in 0..100i32 {
            Execution::call(
                i_isolate,
                DirectHandle::<Object>::from_direct_handle_wasm_exported_function(func_a),
                receiver,
                ConstVector::<DirectHandle<Object>>::new(),
            )
            .check();
        }
    }
    // Ensure that background compilation is being executed.
    StreamTester::run_compiler_tasks(tester);
    // The caching callback should be called within the next second (be generous).
    check!(wait_for_caching(caching_expected_timeout_ms), c"WaitForCaching(caching_expected_timeout_ms)");
    // There should be no other caching happening within the next 20ms.
    check!(!wait_for_caching(no_caching_expected_timeout_ms), c"!WaitForCaching(no_caching_expected_timeout_ms)");
    {
        // Now execute the other two functions 100 times and validate that this
        // triggers another event (but not two).
        let func_b_and_c: [DirectHandle<WasmExportedFunction>; 2] = [
            get_exported_function(i_isolate, DirectHandle::<WasmInstanceObject>::from_handle(instance), c"b".as_ptr())
                .to_handle_checked(),
            get_exported_function(i_isolate, DirectHandle::<WasmInstanceObject>::from_handle(instance), c"c".as_ptr())
                .to_handle_checked(),
        ];
        let receiver = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
        ));
        for _ in 0..100i32 {
            for func in rt::values_in(&raw const func_b_and_c) {
                Execution::call(
                    i_isolate,
                    DirectHandle::<Object>::from_direct_handle_wasm_exported_function(func),
                    receiver,
                    ConstVector::<DirectHandle<Object>>::new(),
                )
                .check();
            }
        }
    }
    // Ensure that background compilation is being executed.
    StreamTester::run_compiler_tasks(tester);
    // The caching callback should be called within the next second (be generous).
    check!(wait_for_caching(caching_expected_timeout_ms), c"WaitForCaching(caching_expected_timeout_ms)");
    // There should be no other caching happening within the next 20ms.
    check!(!wait_for_caching(no_caching_expected_timeout_ms), c"!WaitForCaching(no_caching_expected_timeout_ms)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_more_functions_can_be_serialized_callback_with_timeout(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_WITH_TIMEOUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_more_functions_can_be_serialized_callback_with_timeout_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_WITH_TIMEOUT_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1594)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1594), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1594), UniquePtrStreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest>, UniquePtrStreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest>::new_streaming_compilation_test_async_test_more_functions_can_be_serialized_callback_with_timeout_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_more_functions_can_be_serialized_callback_with_timeout(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_WITH_TIMEOUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_more_functions_can_be_serialized_callback_with_timeout_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_WITH_TIMEOUT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1594)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1594), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1594), UniquePtrStreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest>, UniquePtrStreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest>::new_streaming_compilation_test_single_threaded_test_more_functions_can_be_serialized_callback_with_timeout_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure {
    pub last_time_callback_was_called: *mut TimeTicks,
    pub caching_was_triggered: *mut Semaphore,
}

impl RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut module: shared_ptr<NativeModule>) {
        let _module = rt::guard(&raw mut module);
        let now = TimeTicks::now();
        let ms_since_last_time = TimeDelta::in_milliseconds(&now.base.sub(*(*this).last_time_callback_was_called));
        // The timeout should have been respected.
        let _cmp = cmp_le_impl(10, ms_since_last_time);
        rt::check!(_cmp, v8_fatal, c"kCachingTimeoutMs <= ms_since_last_time");
        *(*this).last_time_callback_was_called = now;
        Semaphore::signal((*this).caching_was_triggered);
    }
}

pub static RUN_STREAM_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_WITH_TIMEOUT_BYTES: rt::Const<[u8; 40]> =
    rt::Const::new([
        WASM_MAGIC as u8,
        (WASM_MAGIC >> 8) as u8,
        (WASM_MAGIC >> 16) as u8,
        (WASM_MAGIC >> 24) as u8,
        WASM_VERSION as u8,
        (WASM_VERSION >> 8) as u8,
        (WASM_VERSION >> 16) as u8,
        (WASM_VERSION >> 24) as u8,
        TYPE_SECTION_CODE as u8,
        6,
        1 & ((1 << 7) - 1),
        WASM_FUNCTION_TYPE_CODE,
        1,
        I32_CODE,
        1,
        I32_CODE,
        FUNCTION_SECTION_CODE as u8,
        4,
        3 & ((1 << 7) - 1),
        0 & ((1 << 7) - 1),
        0 & ((1 << 7) - 1),
        0 & ((1 << 7) - 1),
        EXPORT_SECTION_CODE as u8,
        13,
        3 & ((1 << 7) - 1),
        1,
        b'a',
        EXTERNAL_FUNCTION,
        0 & ((1 << 7) - 1),
        1,
        b'b',
        EXTERNAL_FUNCTION,
        1 & ((1 << 7) - 1),
        1,
        b'c',
        EXTERNAL_FUNCTION,
        2 & ((1 << 7) - 1),
        CODE_SECTION_CODE as u8,
        ((1 + size_of::<[i8; 5]>() * 3) & ((1 << 7) - 1)) as u8,
        3 & ((1 << 7) - 1),
    ]);

impl StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_WITH_TIMEOUT_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_WITH_TIMEOUT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_WITH_TIMEOUT_TEST_VTABLE:
    rt::Const<(rt::VTable<StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTestVtable {
            destroy: StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest::destroy,
            delete: |p0| unsafe {
                StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
            test_body: StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTestVtable {
    pub destroy:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest),
    pub delete:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest),
    pub set_up:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest),
    pub tear_down:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest),
    pub test_body:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_WITH_TIMEOUT_TEST_VTABLE: rt::Const<(rt::VTable<StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTestVtable { destroy: StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest::destroy, delete: |p0| unsafe {
        StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) }, test_body: StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

rt::forward!(RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure as CallWithModule: call(this: *const Self, module: shared_ptr<NativeModule>) = Self::call);

pub unsafe fn run_stream_test_hard_caching_threshold(platform: *mut MockPlatform, isolate: *mut Isolate) {
    // The "more functions can be serialized" callback will only be triggered with
    // dynamic tiering, so skip this test if dynamic tiering is disabled.
    if !V8_FLAGS.wasm_dynamic_tiering.to_bool() {
        return;
    }
    // Reduce the caching threshold to 1 byte and set the hard threshold to 10
    // bytes so that one small function hits both thresholds.
    rt::object!(caching_threshold = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_caching_threshold, 1));
    rt::object!(
        caching_hard_threshold = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_caching_hard_threshold, 10)
    );
    // Set a caching timeout such that the hard threshold has any meaning. This
    // timeout should never be reached.
    let caching_timeout_ms: i32 = 1000;
    rt::object!(
        caching_timeout =
            FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_caching_timeout_ms, caching_timeout_ms)
    );
    // Use a semaphore to wait for the caching event on the main thread.
    let mut caching_was_triggered = AtomicBool::from_d(false);
    rt::object!(tester = StreamTester::construct(isolate));
    {
        rt::temp!(t, shared_ptr<StreamingDecoder>);
        rt::temp!(t_2, function<*const __policy_storage, *const shared_ptr<NativeModule>>);
        *t.p() = StreamTester::stream(tester);
        StreamingDecoder::set_more_functions_can_be_serialized_callback((*t.live()).arrow(), {
            function::<*const __policy_storage, *const shared_ptr<NativeModule>>::construct::<
                RunStreamTestHardCachingThresholdClosure,
            >(
                t_2.p(),
                RunStreamTestHardCachingThresholdClosure { caching_was_triggered: &raw mut caching_was_triggered },
            );
            t_2.live()
        });
    }
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_HARD_CACHING_THRESHOLD_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_HARD_CACHING_THRESHOLD_BYTES.p()),
    );
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_fulfilled(tester), c"tester.IsPromiseFulfilled()");
    check!(
        !__atomic_base::<bool, __cxx_atomic_base_impl<bool>>::to_bool(&raw const caching_was_triggered.base),
        c"!caching_was_triggered"
    );
    {
        // Create an instance.
        let i_isolate = isolate as *mut isolate::Isolate;
        rt::scoped!(
            ErrorThrower,
            thrower = ErrorThrower::new(i_isolate, c"TestMoreFunctionsCanBeSerializedCallback".as_ptr())
        );
        let instance = WasmEngine::sync_instantiate(
            get_wasm_engine(),
            i_isolate,
            &raw mut thrower,
            StreamTester::module_object(tester),
            MaybeDirectHandle::<JSReceiver>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
        .to_handle_checked();
        check!(!ErrorThrower::error(&raw const thrower), c"!thrower.error()");
        check!(
            !__atomic_base::<bool, __cxx_atomic_base_impl<bool>>::to_bool(&raw const caching_was_triggered.base),
            c"!caching_was_triggered"
        );
        // Execute the function 100 times (which triggers tier-up and hence
        // caching).
        let func_a = get_exported_function(i_isolate, instance, c"a".as_ptr()).to_handle_checked();
        let receiver = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
        ));
        for _ in 0..100i32 {
            Execution::call(
                i_isolate,
                DirectHandle::<Object>::from_direct_handle_wasm_exported_function(func_a),
                receiver,
                ConstVector::<DirectHandle<Object>>::new(),
            )
            .check();
        }
    }
    // Ensure that background compilation is being executed.
    StreamTester::run_compiler_tasks(tester);
    // Caching should have been triggered now.
    rt::check!(
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::to_bool(&raw const caching_was_triggered.base),
        v8_fatal,
        c"caching_was_triggered"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestHardCachingThresholdTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestHardCachingThresholdTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_hard_caching_threshold(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_HARD_CACHING_THRESHOLD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_hard_caching_threshold_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_HARD_CACHING_THRESHOLD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestHardCachingThreshold".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1734)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1734), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1734), UniquePtrStreamingCompilationTestAsyncTestHardCachingThresholdTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestHardCachingThresholdTest>, UniquePtrStreamingCompilationTestAsyncTestHardCachingThresholdTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestHardCachingThresholdTest>::new_streaming_compilation_test_async_test_hard_caching_threshold_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestHardCachingThresholdTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestHardCachingThresholdTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_hard_caching_threshold(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_HARD_CACHING_THRESHOLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_hard_caching_threshold_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_HARD_CACHING_THRESHOLD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestHardCachingThreshold".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1734)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1734), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1734), UniquePtrStreamingCompilationTestSingleThreadedTestHardCachingThresholdTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestHardCachingThresholdTest>, UniquePtrStreamingCompilationTestSingleThreadedTestHardCachingThresholdTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestHardCachingThresholdTest>::new_streaming_compilation_test_single_threaded_test_hard_caching_threshold_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStreamTestHardCachingThresholdClosure {
    pub caching_was_triggered: *mut AtomicBool,
}

impl RunStreamTestHardCachingThresholdClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, module: *const shared_ptr<NativeModule>) {
        AtomicBool::assign((*this).caching_was_triggered, true);
    }
}

pub static RUN_STREAM_TEST_HARD_CACHING_THRESHOLD_BYTES: rt::Const<[u8; 35]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    6,
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    1,
    I32_CODE,
    1,
    I32_CODE,
    FUNCTION_SECTION_CODE as u8,
    2,
    1 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    EXPORT_SECTION_CODE as u8,
    5,
    1 & ((1 << 7) - 1),
    1,
    b'a',
    EXTERNAL_FUNCTION,
    0 & ((1 << 7) - 1),
    CODE_SECTION_CODE as u8,
    6,
    1 & ((1 << 7) - 1),
    4,
    0 & ((1 << 7) - 1),
    EXPR_LOCAL_GET as u8,
    0,
    EXPR_END as u8,
]);

impl StreamingCompilationTestAsyncTestHardCachingThresholdTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_HARD_CACHING_THRESHOLD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestHardCachingThresholdTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_HARD_CACHING_THRESHOLD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestHardCachingThresholdTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestHardCachingThresholdTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestHardCachingThresholdTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestHardCachingThresholdTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestHardCachingThresholdTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestHardCachingThresholdTest),
    pub setup:
        unsafe fn(*mut StreamingCompilationTestAsyncTestHardCachingThresholdTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_HARD_CACHING_THRESHOLD_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestHardCachingThresholdTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestHardCachingThresholdTestVtable {
        destroy: StreamingCompilationTestAsyncTestHardCachingThresholdTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestHardCachingThresholdTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestHardCachingThresholdTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestHardCachingThresholdTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestHardCachingThresholdTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestHardCachingThresholdTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestHardCachingThresholdTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestHardCachingThresholdTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestHardCachingThresholdTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestHardCachingThresholdTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_HARD_CACHING_THRESHOLD_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestHardCachingThresholdTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestHardCachingThresholdTestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestHardCachingThresholdTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestHardCachingThresholdTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestHardCachingThresholdTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(RunStreamTestHardCachingThresholdClosure as CallWithArgs<*const shared_ptr<NativeModule>, ()>: call(this: *const Self, module: *const shared_ptr<NativeModule>) = Self::call);

/// Regression test: if the hard caching threshold is reached while a delayed
/// {TriggerCodeCachingAfterTimeoutTask} is pending, the task finds
/// {bytes_since_last_chunk} below the threshold and returns early. It must
/// still reset {last_top_tier_compilation_timestamp}, otherwise no further
/// timeout task is ever posted for subsequent tier-up batches.
pub unsafe fn run_stream_regress_caching_timeout_stuck_after_hard_threshold(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    // The "more functions can be serialized" callback will only be triggered with
    // dynamic tiering, so skip this test if dynamic tiering is disabled.
    if !V8_FLAGS.wasm_dynamic_tiering.to_bool() {
        return;
    }
    // With {single_threaded}, caching is always triggered immediately and no
    // timeout task is involved.
    if V8_FLAGS.single_threaded.to_bool() {
        return;
    }
    // The soft threshold is tiny, so that tiering up a single function reaches
    // it. The hard threshold is initially huge and lowered after Step 1 once we
    // know the compiled size of a single function.
    rt::object!(caching_threshold = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_caching_threshold, 1));
    let caching_timeout_ms: i32 = 50;
    rt::object!(
        caching_timeout =
            FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_caching_timeout_ms, caching_timeout_ms)
    );
    rt::object!(
        caching_hard_threshold =
            FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_caching_hard_threshold, 1_000_000)
    );
    rt::object!(caching_was_triggered = Semaphore::construct(0));
    rt::object!(tester = StreamTester::construct(isolate));
    {
        rt::temp!(t, shared_ptr<StreamingDecoder>);
        rt::temp!(t_2, function<*const __policy_storage, *const shared_ptr<NativeModule>>);
        *t.p() = StreamTester::stream(tester);
        StreamingDecoder::set_more_functions_can_be_serialized_callback((*t.live()).arrow(), {
            function::<*const __policy_storage, *const shared_ptr<NativeModule>>::construct::<
                RunStreamRegressCachingTimeoutStuckAfterHardThresholdClosure,
            >(
                t_2.p(), RunStreamRegressCachingTimeoutStuckAfterHardThresholdClosure { caching_was_triggered }
            );
            t_2.live()
        });
    }
    // Wait for up to {ms} milliseconds for a caching event, running compiler
    // tasks in between.
    let wait_for_caching = move |ms: i32| -> bool {
        let one_ms = TimeDelta { delta: 1000 };
        for _ in 0..ms {
            if Semaphore::wait_for(caching_was_triggered, &raw const one_ms) {
                return true;
            }
            StreamTester::run_compiler_tasks(tester);
        }
        false
    };
    let mut code: [u8; 5] = [/* body */ 4, u32v_1_2!(), EXPR_LOCAL_GET as u8, 0, EXPR_END as u8];
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_REGRESS_CACHING_TIMEOUT_STUCK_AFTER_HARD_THRESHOLD_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_REGRESS_CACHING_TIMEOUT_STUCK_AFTER_HARD_THRESHOLD_BYTES.p()),
    );
    for _ in 0..4i32 {
        StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    }
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_fulfilled(tester), c"tester.IsPromiseFulfilled()");
    let i_isolate = isolate as *mut isolate::Isolate;
    let instance: Handle<WasmInstanceObject>;
    {
        rt::scoped!(
            ErrorThrower,
            thrower = ErrorThrower::new(i_isolate, c"RegressCachingTimeoutStuckAfterHard".as_ptr())
        );
        instance = indirect_handle_with_isolate::<WasmInstanceObject>(
            WasmEngine::sync_instantiate(
                get_wasm_engine(),
                i_isolate,
                &raw mut thrower,
                StreamTester::module_object(tester),
                MaybeDirectHandle::<JSReceiver>::new(),
                MaybeDirectHandle::<Map>::new(),
            )
            .to_handle_checked(),
            i_isolate,
        );
        check!(!ErrorThrower::error(&raw const thrower), c"!thrower.error()");
    }
    // Step 1: Tier up one function. This passes the soft threshold (but not the
    // hard threshold), hence schedules a delayed caching task and sets
    // {last_top_tier_compilation_timestamp}.
    trigger_tier_up(
        i_isolate,
        WasmInstanceObject::trusted_data(
            instance.arrow().arrow(),
            IsolateForSandbox::new::<isolate::Isolate>(i_isolate),
        ),
        0,
    );
    StreamTester::run_compiler_tasks(tester);
    let one_func_size: usize;
    {
        rt::object!(code_scope = WasmCodeRefScope::construct());
        rt::scoped!(CppGCManagedPtr<NativeModule>, module = StreamTester::native_module(tester));
        check!(
            !NativeModule::get_code(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module), 0).is_null()
                && !WasmCode::is_liftoff(NativeModule::get_code(
                    CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module),
                    0
                )),
            c"module->GetCode(0) != nullptr && !module->GetCode(0)->is_liftoff()"
        );
        one_func_size = WasmCode::instructions(NativeModule::get_code(
            CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module),
            0,
        ))
        .size();
        check_lt_4!(0, one_func_size, c"0 < one_func_size");
    }
    // Set the hard threshold to 2x a single function's code size, so that a
    // single function stays below it while two or more functions reach it.
    FlagValue::<i32>::set(
        &raw mut (*V8_FLAGS.p()).wasm_caching_hard_threshold,
        2usize.wrapping_mul(one_func_size) as i32,
    );
    // Step 2: Before the timeout expires, tier up more functions such that the
    // hard threshold is reached. This triggers caching immediately and resets
    // {bytes_since_last_chunk}, while the delayed task from Step 1 is still
    // pending.
    trigger_tier_up(
        i_isolate,
        WasmInstanceObject::trusted_data(
            instance.arrow().arrow(),
            IsolateForSandbox::new::<isolate::Isolate>(i_isolate),
        ),
        1,
    );
    trigger_tier_up(
        i_isolate,
        WasmInstanceObject::trusted_data(
            instance.arrow().arrow(),
            IsolateForSandbox::new::<isolate::Isolate>(i_isolate),
        ),
        2,
    );
    StreamTester::run_compiler_tasks(tester);
    {
        rt::object!(code_scope = WasmCodeRefScope::construct());
        rt::scoped!(CppGCManagedPtr<NativeModule>, module = StreamTester::native_module(tester));
        let mut total: usize = 0;
        for i in 0..3i32 {
            check!(
                !NativeModule::get_code(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module), i as u32)
                    .is_null()
                    && !WasmCode::is_liftoff(NativeModule::get_code(
                        CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module),
                        i as u32
                    )),
                c"module->GetCode(i) != nullptr && !module->GetCode(i)->is_liftoff()"
            );
            total = total.wrapping_add(
                WasmCode::instructions(NativeModule::get_code(
                    CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut module),
                    i as u32,
                ))
                .size(),
            );
        }
        check_le!(
            V8_FLAGS.wasm_caching_hard_threshold.to_i32() as usize,
            total,
            c"static_cast<size_t>(v8_flags.wasm_caching_hard_threshold) <= total"
        );
    }
    check!(wait_for_caching(10_000), c"WaitForCaching(10'000)");
    // Step 3: Wait for the pending delayed task to run. It finds
    // {bytes_since_last_chunk == 0} and returns early without triggering
    // another caching event.
    check!(!wait_for_caching(3 * 50), c"!WaitForCaching(3 * kCachingTimeoutMs)");
    // Step 4: Tier up another function, passing the soft (but not the hard)
    // threshold again. This must schedule a new timeout task and eventually
    // trigger caching.
    trigger_tier_up(
        i_isolate,
        WasmInstanceObject::trusted_data(
            instance.arrow().arrow(),
            IsolateForSandbox::new::<isolate::Isolate>(i_isolate),
        ),
        3,
    );
    StreamTester::run_compiler_tasks(tester);
    check_with_msg!(wait_for_caching(10_000), c"no caching event after the timeout task returned early");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Regression test: if the hard caching threshold is reached while a delayed
        // {TriggerCodeCachingAfterTimeoutTask} is pending, the task finds
        // {bytes_since_last_chunk} below the threshold and returns early. It must
        // still reset {last_top_tier_compilation_timestamp}, otherwise no further
        // timeout task is ever posted for subsequent tier-up batches.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_regress_caching_timeout_stuck_after_hard_threshold(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_REGRESS_CACHING_TIMEOUT_STUCK_AFTER_HARD_THRESHOLD_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_regress_caching_timeout_stuck_after_hard_threshold_test_test_info()
{
    *STREAMING_COMPILATION_TEST_ASYNC_REGRESS_CACHING_TIMEOUT_STUCK_AFTER_HARD_THRESHOLD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncRegressCachingTimeoutStuckAfterHardThreshold".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1813)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1813), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1813), UniquePtrStreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest>, UniquePtrStreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest>(TestFactoryImpl::<StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest>::new_streaming_compilation_test_async_regress_caching_timeout_stuck_after_hard_threshold_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Regression test: if the hard caching threshold is reached while a delayed
        // {TriggerCodeCachingAfterTimeoutTask} is pending, the task finds
        // {bytes_since_last_chunk} below the threshold and returns early. It must
        // still reset {last_top_tier_compilation_timestamp}, otherwise no further
        // timeout task is ever posted for subsequent tier-up batches.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_regress_caching_timeout_stuck_after_hard_threshold(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_REGRESS_CACHING_TIMEOUT_STUCK_AFTER_HARD_THRESHOLD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_regress_caching_timeout_stuck_after_hard_threshold_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_REGRESS_CACHING_TIMEOUT_STUCK_AFTER_HARD_THRESHOLD_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1813)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1813), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1813), UniquePtrStreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest>, UniquePtrStreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest>::new_streaming_compilation_test_single_threaded_regress_caching_timeout_stuck_after_hard_threshold_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStreamRegressCachingTimeoutStuckAfterHardThresholdClosure {
    pub caching_was_triggered: *mut Semaphore,
}

impl RunStreamRegressCachingTimeoutStuckAfterHardThresholdClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, module: *const shared_ptr<NativeModule>) {
        Semaphore::signal((*this).caching_was_triggered);
    }
}

pub static RUN_STREAM_REGRESS_CACHING_TIMEOUT_STUCK_AFTER_HARD_THRESHOLD_BYTES: rt::Const<[u8; 45]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    6,
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    1,
    I32_CODE,
    1,
    I32_CODE,
    FUNCTION_SECTION_CODE as u8,
    5,
    4 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    EXPORT_SECTION_CODE as u8,
    17,
    4 & ((1 << 7) - 1),
    1,
    b'a',
    EXTERNAL_FUNCTION,
    0 & ((1 << 7) - 1),
    1,
    b'b',
    EXTERNAL_FUNCTION,
    1 & ((1 << 7) - 1),
    1,
    b'c',
    EXTERNAL_FUNCTION,
    2 & ((1 << 7) - 1),
    1,
    b'd',
    EXTERNAL_FUNCTION,
    3 & ((1 << 7) - 1),
    CODE_SECTION_CODE as u8,
    ((1 + size_of::<[i8; 5]>() * 4) & ((1 << 7) - 1)) as u8,
    4 & ((1 << 7) - 1),
]);

impl StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_REGRESS_CACHING_TIMEOUT_STUCK_AFTER_HARD_THRESHOLD_TEST_VTABLE);
        // Regression test: if the hard caching threshold is reached while a delayed
        // {TriggerCodeCachingAfterTimeoutTask} is pending, the task finds
        // {bytes_since_last_chunk} below the threshold and returns early. It must
        // still reset {last_top_tier_compilation_timestamp}, otherwise no further
        // timeout task is ever posted for subsequent tier-up batches.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_REGRESS_CACHING_TIMEOUT_STUCK_AFTER_HARD_THRESHOLD_TEST_VTABLE
        );
        // Regression test: if the hard caching threshold is reached while a delayed
        // {TriggerCodeCachingAfterTimeoutTask} is pending, the task finds
        // {bytes_since_last_chunk} below the threshold and returns early. It must
        // still reset {last_top_tier_compilation_timestamp}, otherwise no further
        // timeout task is ever posted for subsequent tier-up batches.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_REGRESS_CACHING_TIMEOUT_STUCK_AFTER_HARD_THRESHOLD_TEST_VTABLE: rt::Const<
    (rt::VTable<StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTestVtable {
        destroy: StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest),
    pub tear_down:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest),
    pub test_body:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_REGRESS_CACHING_TIMEOUT_STUCK_AFTER_HARD_THRESHOLD_TEST_VTABLE:
    rt::Const<(
        rt::VTable<StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTestVtable>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTestVtable {
        destroy: StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(RunStreamRegressCachingTimeoutStuckAfterHardThresholdClosure as CallWithArgs<*const shared_ptr<NativeModule>, ()>: call(this: *const Self, module: *const shared_ptr<NativeModule>) = Self::call);

/// Test that a compile error contains the name of the function, even if the name
/// section is not present at the time the error is detected.
pub unsafe fn run_stream_test_compile_error_function_name(platform: *mut MockPlatform, isolate: *mut Isolate) {
    {
        let mut t = rt::room!([bool; 2]);
        *(&raw mut t as *mut bool) = false;
        *(&raw mut t as *mut bool).add(1) = true;
        let range = initializer_list::<bool>::of(&raw mut t);
        for late_names in rt::values(range.begin(), range.end()) {
            rt::object!(tester = StreamTester::construct(isolate));
            StreamTester::on_bytes_received(
                tester,
                BYTES_MODULE_WITH_CODE.p() as *const u8,
                rt::len(BYTES_MODULE_WITH_CODE.p()),
            );
            if late_names {
                StreamTester::run_compiler_tasks(tester);
            }
            StreamTester::on_bytes_received(tester, BYTES_NAMES.p() as *const u8, rt::len(BYTES_NAMES.p()));
            StreamTester::finish_stream(tester);
            StreamTester::run_compiler_tasks(tester);
            check!(StreamTester::is_promise_rejected(tester), c"tester.IsPromiseRejected()");
            let _cmp = cmp_eq_impl_str(c"CompileError: WebAssembly.compileStreaming(): Compiling function #0:\"f\" failed: function body must end with \"end\" opcode @+26".as_ptr(), StreamTester::error_message(tester));
            rt::check!(_cmp, v8_fatal, c"\"CompileError: WebAssembly.compileStreaming(): Compiling function \" \"#0:\\\"f\\\" failed: function body must end with \\\"end\\\" opcode @+26\" == tester.error_message()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestCompileErrorFunctionNameTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestCompileErrorFunctionNameTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that a compile error contains the name of the function, even if the name
        // section is not present at the time the error is detected.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_compile_error_function_name(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_COMPILE_ERROR_FUNCTION_NAME_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_compile_error_function_name_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_COMPILE_ERROR_FUNCTION_NAME_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"AsyncTestCompileErrorFunctionName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1953,
            ))
            .0,
            get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1953
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                1953,
            ),
            UniquePtrStreamingCompilationTestAsyncTestCompileErrorFunctionNameTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<StreamingCompilationTestAsyncTestCompileErrorFunctionNameTest>,
                        UniquePtrStreamingCompilationTestAsyncTestCompileErrorFunctionNameTest,
                    >(TestFactoryImpl::<
                        StreamingCompilationTestAsyncTestCompileErrorFunctionNameTest,
                    >::new_streaming_compilation_test_async_test_compile_error_function_name_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that a compile error contains the name of the function, even if the name
        // section is not present at the time the error is detected.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_compile_error_function_name(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_COMPILE_ERROR_FUNCTION_NAME_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_compile_error_function_name_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_COMPILE_ERROR_FUNCTION_NAME_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestCompileErrorFunctionName".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1953)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1953), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 1953), UniquePtrStreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest>, UniquePtrStreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest>::new_streaming_compilation_test_single_threaded_test_compile_error_function_name_test())).0) as *mut TestFactoryBase)
    };
}

pub static BYTES_MODULE_WITH_CODE: rt::Const<[u8; 26]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    1,
    I32_CODE,
    1,
    I32_CODE,
    FUNCTION_SECTION_CODE as u8,
    2 & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    0,
    CODE_SECTION_CODE as u8,
    4 & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    2,
    0,
    EXPR_NOP as u8,
]);

pub static BYTES_NAMES: rt::Const<[u8; 13]> = rt::Const::new([
    UNKNOWN_SECTION_CODE as u8,
    11 & ((1 << 7) - 1),
    4,
    b'n',
    b'a',
    b'm',
    b'e',
    NameSectionKindCode::FunctionCode as u8,
    4,
    1,
    0,
    1,
    b'f',
]);

impl StreamingCompilationTestAsyncTestCompileErrorFunctionNameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_COMPILE_ERROR_FUNCTION_NAME_TEST_VTABLE);
        // Test that a compile error contains the name of the function, even if the name
        // section is not present at the time the error is detected.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_COMPILE_ERROR_FUNCTION_NAME_TEST_VTABLE);
        // Test that a compile error contains the name of the function, even if the name
        // section is not present at the time the error is detected.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestCompileErrorFunctionNameTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestCompileErrorFunctionNameTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestCompileErrorFunctionNameTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestCompileErrorFunctionNameTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestCompileErrorFunctionNameTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestCompileErrorFunctionNameTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestCompileErrorFunctionNameTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_COMPILE_ERROR_FUNCTION_NAME_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestCompileErrorFunctionNameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestCompileErrorFunctionNameTestVtable {
        destroy: StreamingCompilationTestAsyncTestCompileErrorFunctionNameTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestCompileErrorFunctionNameTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestCompileErrorFunctionNameTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_COMPILE_ERROR_FUNCTION_NAME_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_stream_test_set_module_code_section(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 6] = [
        /* functions count */ 1 & (1u8 << 7).wrapping_sub(1),
        /* body size */ 4 & (1u8 << 7).wrapping_sub(1),
        u32v_1_2!(),
        EXPR_LOCAL_GET as u8,
        0,
        /* body */ EXPR_END as u8,
    ];
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_TEST_SET_MODULE_CODE_SECTION_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_TEST_SET_MODULE_CODE_SECTION_BYTES.p()),
    );
    StreamTester::on_bytes_received(tester, &raw mut code as *const u8, arraysize!(code));
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    let _cmp = cmp_eq_impl_u32(
        (*NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(
            &mut rt::scoped(StreamTester::native_module(tester)).0,
        )))
        .code
        .offset(),
        rt::len(RUN_STREAM_TEST_SET_MODULE_CODE_SECTION_BYTES.p()),
    );
    rt::check!(_cmp, v8_fatal, c"tester.native_module()->module()->code.offset() == (sizeof(ArraySizeHelper(bytes)))");
    let _cmp = cmp_eq_impl_u32(
        (*NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(
            &mut rt::scoped(StreamTester::native_module(tester)).0,
        )))
        .code
        .length(),
        arraysize!(code),
    );
    rt::check!(_cmp, v8_fatal, c"tester.native_module()->module()->code.length() == (sizeof(ArraySizeHelper(code)))");
    check!(StreamTester::is_promise_fulfilled(tester), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestSetModuleCodeSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestSetModuleCodeSectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_set_module_code_section(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_SET_MODULE_CODE_SECTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_set_module_code_section_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_SET_MODULE_CODE_SECTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestSetModuleCodeSection".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2007)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2007), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2007), UniquePtrStreamingCompilationTestAsyncTestSetModuleCodeSectionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestSetModuleCodeSectionTest>, UniquePtrStreamingCompilationTestAsyncTestSetModuleCodeSectionTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestSetModuleCodeSectionTest>::new_streaming_compilation_test_async_test_set_module_code_section_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_set_module_code_section(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SET_MODULE_CODE_SECTION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_set_module_code_section_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SET_MODULE_CODE_SECTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestSetModuleCodeSection".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2007)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2007), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2007), UniquePtrStreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest>, UniquePtrStreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest>::new_streaming_compilation_test_single_threaded_test_set_module_code_section_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_STREAM_TEST_SET_MODULE_CODE_SECTION_BYTES: rt::Const<[u8; 22]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    (1 + 5) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    1,
    I32_CODE,
    1,
    I32_CODE,
    FUNCTION_SECTION_CODE as u8,
    2 & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    0,
    CODE_SECTION_CODE as u8,
    (size_of::<[i8; 6]>() & ((1 << 7) - 1)) as u8,
]);

impl StreamingCompilationTestAsyncTestSetModuleCodeSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_SET_MODULE_CODE_SECTION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SET_MODULE_CODE_SECTION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestSetModuleCodeSectionTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestSetModuleCodeSectionTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestSetModuleCodeSectionTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestSetModuleCodeSectionTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestSetModuleCodeSectionTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestSetModuleCodeSectionTest),
    pub setup:
        unsafe fn(*mut StreamingCompilationTestAsyncTestSetModuleCodeSectionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_SET_MODULE_CODE_SECTION_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestSetModuleCodeSectionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestSetModuleCodeSectionTestVtable {
        destroy: StreamingCompilationTestAsyncTestSetModuleCodeSectionTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestSetModuleCodeSectionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestSetModuleCodeSectionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SET_MODULE_CODE_SECTION_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test that profiler does not crash when module is only partly compiled.
pub unsafe fn run_stream_test_profiling_mid_streaming(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    let i_isolate = isolate as *mut isolate::Isolate;
    let zone = StreamTester::zone(tester);
    // Build module with one exported (named) function.
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    {
        let sigs = rt::room!(TestSignatures);
        rt::object!(builder = WasmModuleBuilder::construct(zone));
        let f = WasmModuleBuilder::add_function(builder, TestSignatures::v_v());
        WasmFunctionBuilder::emit_code(f, initializer_list::of(&[EXPR_END as u8]));
        WasmModuleBuilder::add_export(builder, string_view::of(c"foo"), f);
        WasmModuleBuilder::write_to(builder, &raw mut buffer);
    }
    // Start profiler to force code logging.
    let cpu_profiler =
        CpuProfiler::make(isolate, CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfiler::start_profiling_cpu_profiling_options(
            cpu_profiler,
            v8_primitive::String::empty(isolate),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            ),
        );
    }
    // Send incomplete wire bytes and start compilation.
    StreamTester::on_bytes_received(
        tester,
        ZoneBuffer::begin(&raw const buffer),
        rt::ptr_diff(ZoneBuffer::end(&raw const buffer), ZoneBuffer::begin(&raw const buffer)) as usize,
    );
    StreamTester::run_compiler_tasks(tester);
    // Trigger code logging explicitly like the profiler would do.
    check!(WasmCode::should_be_logged(i_isolate), c"WasmCode::ShouldBeLogged(i_isolate)");
    WasmEngine::log_outstanding_codes_for_isolate(get_wasm_engine(), i_isolate);
    check!(StreamTester::is_promise_pending(tester), c"tester.IsPromisePending()");
    // Finalize stream, stop profiler and clean up.
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
    check!(StreamTester::is_promise_fulfilled(tester), c"tester.IsPromiseFulfilled()");
    let profile = CpuProfiler::stop_profiling(cpu_profiler, v8_primitive::String::empty(isolate));
    CpuProfile::delete(profile);
    CpuProfiler::dispose(cpu_profiler);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestProfilingMidStreamingTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestProfilingMidStreamingTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that profiler does not crash when module is only partly compiled.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_profiling_mid_streaming(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_PROFILING_MID_STREAMING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_profiling_mid_streaming_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_PROFILING_MID_STREAMING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestProfilingMidStreaming".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2041)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2041), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2041), UniquePtrStreamingCompilationTestAsyncTestProfilingMidStreamingTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestProfilingMidStreamingTest>, UniquePtrStreamingCompilationTestAsyncTestProfilingMidStreamingTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestProfilingMidStreamingTest>::new_streaming_compilation_test_async_test_profiling_mid_streaming_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that profiler does not crash when module is only partly compiled.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_profiling_mid_streaming(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_PROFILING_MID_STREAMING_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_profiling_mid_streaming_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_PROFILING_MID_STREAMING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestProfilingMidStreaming".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2041)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2041), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2041), UniquePtrStreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest>, UniquePtrStreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest>::new_streaming_compilation_test_single_threaded_test_profiling_mid_streaming_test())).0) as *mut TestFactoryBase)
    };
}

impl StreamingCompilationTestAsyncTestProfilingMidStreamingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_PROFILING_MID_STREAMING_TEST_VTABLE);
        // Test that profiler does not crash when module is only partly compiled.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_PROFILING_MID_STREAMING_TEST_VTABLE);
        // Test that profiler does not crash when module is only partly compiled.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestProfilingMidStreamingTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestProfilingMidStreamingTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestProfilingMidStreamingTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestProfilingMidStreamingTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestProfilingMidStreamingTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestProfilingMidStreamingTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestProfilingMidStreamingTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_PROFILING_MID_STREAMING_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestProfilingMidStreamingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestProfilingMidStreamingTestVtable {
        destroy: StreamingCompilationTestAsyncTestProfilingMidStreamingTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestProfilingMidStreamingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestProfilingMidStreamingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_PROFILING_MID_STREAMING_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTestVtable {
        destroy: StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_stream_tier_down_with_error(platform: *mut MockPlatform, isolate: *mut Isolate) {
    // https://crbug.com/1160031
    rt::object!(tester = StreamTester::construct(isolate));
    let i_isolate = isolate as *mut isolate::Isolate;
    let zone = StreamTester::zone(tester);
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    {
        let sigs = rt::room!(TestSignatures);
        rt::object!(builder = WasmModuleBuilder::construct(zone));
        // Type error at i32.add.
        WasmFunctionBuilder::emit(WasmModuleBuilder::add_function(builder, TestSignatures::v_v()), EXPR_I32_ADD);
        WasmModuleBuilder::write_to(builder, &raw mut buffer);
    }
    WasmEngine::enter_debugging_for_isolate(get_wasm_engine(), i_isolate);
    StreamTester::on_bytes_received(tester, ZoneBuffer::begin(&raw const buffer), ZoneBuffer::size(&raw const buffer));
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTierDownWithErrorTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTierDownWithErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_tier_down_with_error(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TIER_DOWN_WITH_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_tier_down_with_error_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TIER_DOWN_WITH_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTierDownWithError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2081)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2081), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2081), UniquePtrStreamingCompilationTestAsyncTierDownWithErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTierDownWithErrorTest>, UniquePtrStreamingCompilationTestAsyncTierDownWithErrorTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTierDownWithErrorTest>::new_streaming_compilation_test_async_tier_down_with_error_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTierDownWithErrorTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTierDownWithErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_tier_down_with_error(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TIER_DOWN_WITH_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_tier_down_with_error_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TIER_DOWN_WITH_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTierDownWithError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2081)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2081), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2081), UniquePtrStreamingCompilationTestSingleThreadedTierDownWithErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTierDownWithErrorTest>, UniquePtrStreamingCompilationTestSingleThreadedTierDownWithErrorTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTierDownWithErrorTest>::new_streaming_compilation_test_single_threaded_tier_down_with_error_test())).0) as *mut TestFactoryBase)
    };
}

impl StreamingCompilationTestAsyncTierDownWithErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TIER_DOWN_WITH_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTierDownWithErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TIER_DOWN_WITH_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTierDownWithErrorTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTierDownWithErrorTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTierDownWithErrorTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTierDownWithErrorTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTierDownWithErrorTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTierDownWithErrorTest),
    pub setup: unsafe fn(*mut StreamingCompilationTestAsyncTierDownWithErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TIER_DOWN_WITH_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTierDownWithErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTierDownWithErrorTestVtable {
        destroy: StreamingCompilationTestAsyncTierDownWithErrorTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTierDownWithErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTierDownWithErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTierDownWithErrorTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTierDownWithErrorTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTierDownWithErrorTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTierDownWithErrorTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTierDownWithErrorTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTierDownWithErrorTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTierDownWithErrorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TIER_DOWN_WITH_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedTierDownWithErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTierDownWithErrorTestVtable {
        destroy: StreamingCompilationTestSingleThreadedTierDownWithErrorTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedTierDownWithErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedTierDownWithErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_stream_regress1334651(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::object!(tester = StreamTester::construct(isolate));
    StreamTester::on_bytes_received(
        tester,
        RUN_STREAM_REGRESS1334651_BYTES.p() as *const u8,
        rt::len(RUN_STREAM_REGRESS1334651_BYTES.p()),
    );
    StreamTester::finish_stream(tester);
    StreamTester::run_compiler_tasks(tester);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncRegress1334651Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncRegress1334651Test {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_regress1334651(WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_REGRESS1334651_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_regress1334651_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_REGRESS1334651_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncRegress1334651".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2103)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2103), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2103), UniquePtrStreamingCompilationTestAsyncRegress1334651Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncRegress1334651Test>, UniquePtrStreamingCompilationTestAsyncRegress1334651Test>(TestFactoryImpl::<StreamingCompilationTestAsyncRegress1334651Test>::new_streaming_compilation_test_async_regress1334651_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedRegress1334651Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedRegress1334651Test {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_regress1334651(WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_REGRESS1334651_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_regress1334651_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_REGRESS1334651_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SingleThreadedRegress1334651".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                2103,
            ))
            .0,
            get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2103
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2103,
            ),
            UniquePtrStreamingCompilationTestSingleThreadedRegress1334651Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<StreamingCompilationTestSingleThreadedRegress1334651Test>,
                    UniquePtrStreamingCompilationTestSingleThreadedRegress1334651Test,
                >(TestFactoryImpl::<
                    StreamingCompilationTestSingleThreadedRegress1334651Test,
                >::new_streaming_compilation_test_single_threaded_regress1334651_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static RUN_STREAM_REGRESS1334651_BYTES: rt::Const<[u8; 14]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    CODE_SECTION_CODE as u8,
    1,
    0 & ((1 << 7) - 1),
    UNKNOWN_SECTION_CODE as u8,
    1,
    0,
]);

impl StreamingCompilationTestAsyncRegress1334651Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(STREAMING_COMPILATION_TEST_ASYNC_REGRESS1334651_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedRegress1334651Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_REGRESS1334651_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncRegress1334651TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncRegress1334651Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncRegress1334651Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncRegress1334651Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncRegress1334651Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncRegress1334651Test),
    pub setup: unsafe fn(*mut StreamingCompilationTestAsyncRegress1334651Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_REGRESS1334651_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncRegress1334651TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncRegress1334651TestVtable {
        destroy: StreamingCompilationTestAsyncRegress1334651Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncRegress1334651Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncRegress1334651Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedRegress1334651TestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedRegress1334651Test),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedRegress1334651Test),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedRegress1334651Test),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedRegress1334651Test),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedRegress1334651Test),
    pub setup:
        unsafe fn(*mut StreamingCompilationTestSingleThreadedRegress1334651Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_REGRESS1334651_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedRegress1334651TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedRegress1334651TestVtable {
        destroy: StreamingCompilationTestSingleThreadedRegress1334651Test::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedRegress1334651Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedRegress1334651Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_stream_streaming_error_crash_key_reused(platform: *mut MockPlatform, isolate: *mut Isolate) {
    rt::scoped!(
        RunStreamStreamingErrorCrashKeyReusedState,
        local_state = RunStreamStreamingErrorCrashKeyReusedState::new()
    );
    *RUN_STREAM_STREAMING_ERROR_CRASH_KEY_REUSED_STATE.p() = &raw mut local_state;
    v8_initialization::V8::set_crash_key_callbacks(
        Some(move |key: *const i8, size: i32| -> *mut rt::c_void {
            let size = CrashKeySize::from_raw(size);
            check_eq!(
                0,
                strcmp(key, c"v8-wasm-streaming-error".as_ptr()),
                c"0 == strcmp(key, \"v8-wasm-streaming-error\")"
            );
            let _cmp = cmp_eq_impl_crash_key_size(CrashKeySize::Size1024, size);
            rt::check!(_cmp, v8_fatal, c"v8::CrashKeySize::Size1024 == size");
            let p = &raw mut (**RUN_STREAM_STREAMING_ERROR_CRASH_KEY_REUSED_STATE.p()).alloc_count;
            *p = (*p).wrapping_add(1);
            DUMMY_KEY.p() as *mut rt::c_void
        }),
        Some(move |key: *mut rt::c_void, value: string_view| {
            let _cmp = cmp_eq_impl_ptr_ptr_2::<i32, rt::c_void>(DUMMY_KEY.p(), key);
            rt::check!(_cmp, v8_fatal, c"&dummy_key == key");
            let p = &raw mut (**RUN_STREAM_STREAMING_ERROR_CRASH_KEY_REUSED_STATE.p()).set_count;
            *p = (*p).wrapping_add(1);
            {
                rt::temp!(t, string);
                *t.p() = string::with_t(value, rt::zeroed!(allocator<i8>));
                let a = t.live();
                string::assign_move(&raw mut (**RUN_STREAM_STREAMING_ERROR_CRASH_KEY_REUSED_STATE.p()).last_value, a);
            }
        }),
    );
    {
        rt::object!(tester = StreamTester::construct(isolate));
        StreamTester::on_bytes_received(tester, TRUNCATED_HEADER.p() as *const u8, rt::len(TRUNCATED_HEADER.p()));
        StreamTester::finish_stream(tester);
        StreamTester::run_compiler_tasks(tester);
        check!(StreamTester::is_promise_rejected(tester), c"tester.IsPromiseRejected()");
        check_eq!(1, local_state.alloc_count, c"1 == local_state.alloc_count");
        check_eq!(1, local_state.set_count, c"1 == local_state.set_count");
        let _cmp = cmp_eq_impl_str(c"StreamingDecoder failed".as_ptr(), &raw const local_state.last_value);
        rt::check!(_cmp, v8_fatal, c"\"StreamingDecoder failed\" == local_state.last_value");
    }
    {
        rt::object!(tester = StreamTester::construct(isolate));
        StreamTester::on_bytes_received(tester, INVALID_HEADER.p() as *const u8, rt::len(INVALID_HEADER.p()));
        StreamTester::finish_stream(tester);
        StreamTester::run_compiler_tasks(tester);
        check!(StreamTester::is_promise_rejected(tester), c"tester.IsPromiseRejected()");
        check_eq!(1, local_state.alloc_count, c"1 == local_state.alloc_count");
        check_eq!(2, local_state.set_count, c"2 == local_state.set_count");
        check!(
            string::starts_with_str(&raw const local_state.last_value, c"ModuleDecoder: ".as_ptr()),
            c"local_state.last_value.starts_with(\"ModuleDecoder: \")"
        );
    }
    // A secondary (e.g. worker) Isolate uses the process-wide callbacks
    // registered via V8::set_crash_key_callbacks.
    {
        rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_p(ArrayBufferAllocator::new_default_allocator()));
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = allocator.get();
        let worker_isolate = Isolate::make(create_params);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(worker_isolate));
            let _handle_scope = rt::scoped(HandleScope::new(worker_isolate));
            let worker_context = Context::make(
                worker_isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::object!(context_scope = ContextScope::construct(worker_context));
            rt::object!(tester = StreamTester::construct(worker_isolate));
            StreamTester::on_bytes_received(
                tester,
                RUN_STREAM_STREAMING_ERROR_CRASH_KEY_REUSED_TRUNCATED_HEADER.p() as *const u8,
                rt::len(RUN_STREAM_STREAMING_ERROR_CRASH_KEY_REUSED_TRUNCATED_HEADER.p()),
            );
            StreamTester::finish_stream(tester);
            StreamTester::run_compiler_tasks(tester);
            check!(StreamTester::is_promise_rejected(tester), c"tester.IsPromiseRejected()");
            check_eq!(1, local_state.alloc_count, c"1 == local_state.alloc_count");
            check_eq!(3, local_state.set_count, c"3 == local_state.set_count");
            let _cmp = cmp_eq_impl_str(c"StreamingDecoder failed".as_ptr(), &raw const local_state.last_value);
            rt::check!(_cmp, v8_fatal, c"\"StreamingDecoder failed\" == local_state.last_value");
        }
        Isolate::dispose(worker_isolate);
    }
    // Eager baseline compilation failing after on_finished_stream (via
    // CompilationStateCallback -> do_sync<Fail>() in async mode, or synchronously
    // in on_finished_stream in single-threaded mode).
    if !FlagValues::WASM_JITLESS.to_bool() {
        rt::object!(
            eager_compile = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_lazy_compilation, false)
        );
        rt::object!(
            tasks_scope = FlagScope::<i32>::construct(
                &raw mut (*V8_FLAGS.p()).wasm_num_compilation_tasks,
                if V8_FLAGS.single_threaded.to_bool() { 0 } else { V8_FLAGS.wasm_num_compilation_tasks.to_i32() }
            )
        );
        rt::object!(tester = StreamTester::construct(isolate));
        let mut buffer = ZoneBuffer::new(StreamTester::zone(tester), ZoneBuffer::INITIAL_SIZE);
        let sigs = rt::room!(TestSignatures);
        rt::object!(builder = WasmModuleBuilder::construct(StreamTester::zone(tester)));
        WasmFunctionBuilder::emit(WasmModuleBuilder::add_function(builder, TestSignatures::v_v()), EXPR_I32_ADD);
        WasmModuleBuilder::write_to(builder, &raw mut buffer);
        StreamTester::on_bytes_received(
            tester,
            ZoneBuffer::begin(&raw const buffer),
            ZoneBuffer::size(&raw const buffer),
        );
        StreamTester::finish_stream(tester);
        StreamTester::run_compiler_tasks(tester);
        check!(StreamTester::is_promise_rejected(tester), c"tester.IsPromiseRejected()");
        check_eq!(1, local_state.alloc_count, c"1 == local_state.alloc_count");
        check_eq!(4, local_state.set_count, c"4 == local_state.set_count");
        let expected_reason: *const i8 = if V8_FLAGS.wasm_num_compilation_tasks.to_i32() == 0 {
            c"CompilationState failed".as_ptr()
        } else {
            c"CompilationStateCallback failed".as_ptr()
        };
        let _cmp = cmp_eq_impl_str(expected_reason, &raw const local_state.last_value);
        rt::check!(_cmp, v8_fatal, c"expected_reason == local_state.last_value");
    }
    v8_initialization::V8::set_crash_key_callbacks(None, None);
    *RUN_STREAM_STREAMING_ERROR_CRASH_KEY_REUSED_STATE.p() =
        std::ptr::null_mut::<RunStreamStreamingErrorCrashKeyReusedState>();
    check!(!V8::has_crash_key_callbacks(), c"!i::V8::HasCrashKeyCallbacks()");
    check!(
        !isolate::Isolate::has_crash_key_string_callbacks(isolate as *mut isolate::Isolate),
        c"!reinterpret_cast<i::Isolate*>(isolate)->HasCrashKeyStringCallbacks()"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_streaming_error_crash_key_reused(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_STREAMING_ERROR_CRASH_KEY_REUSED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_streaming_error_crash_key_reused_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_STREAMING_ERROR_CRASH_KEY_REUSED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"AsyncStreamingErrorCrashKeyReused".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                2114,
            ))
            .0,
            get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2114
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(),
                2114,
            ),
            UniquePtrStreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest>,
                        UniquePtrStreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest,
                    >(TestFactoryImpl::<
                        StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest,
                    >::new_streaming_compilation_test_async_streaming_error_crash_key_reused_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_streaming_error_crash_key_reused(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_STREAMING_ERROR_CRASH_KEY_REUSED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_streaming_error_crash_key_reused_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_STREAMING_ERROR_CRASH_KEY_REUSED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedStreamingErrorCrashKeyReused".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2114)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2114), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2114), UniquePtrStreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest>, UniquePtrStreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest>::new_streaming_compilation_test_single_threaded_streaming_error_crash_key_reused_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStreamStreamingErrorCrashKeyReusedState {
    pub alloc_count: i32,
    pub set_count: i32,
    pub last_value: string,
}

impl RunStreamStreamingErrorCrashKeyReusedState {
    #[inline]
    pub unsafe fn new() -> Self { Self { alloc_count: 0, set_count: 0, last_value: string::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).last_value); }
}

impl rt::Destroy for RunStreamStreamingErrorCrashKeyReusedState {
    #[inline(always)]
    unsafe fn destroy(this: *mut RunStreamStreamingErrorCrashKeyReusedState) {
        RunStreamStreamingErrorCrashKeyReusedState::destroy(this)
    }
}

pub static DUMMY_KEY: rt::Global<i32> = rt::Global::new(0);

pub static RUN_STREAM_STREAMING_ERROR_CRASH_KEY_REUSED_STATE: rt::Global<
    *mut RunStreamStreamingErrorCrashKeyReusedState,
> = rt::Global::new(std::ptr::null_mut::<RunStreamStreamingErrorCrashKeyReusedState>());

pub static TRUNCATED_HEADER: rt::Const<[u8; 4]> = rt::Const::new([0, 1, 2, 3]);

pub static INVALID_HEADER: rt::Const<[u8; 8]> = rt::Const::new([0, 1, 2, 3, 4, 5, 6, 7]);

pub static RUN_STREAM_STREAMING_ERROR_CRASH_KEY_REUSED_TRUNCATED_HEADER: rt::Const<[u8; 4]> =
    rt::Const::new([0, 1, 2, 3]);

impl StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_STREAMING_ERROR_CRASH_KEY_REUSED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_STREAMING_ERROR_CRASH_KEY_REUSED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_STREAMING_ERROR_CRASH_KEY_REUSED_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTestVtable {
        destroy: StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_STREAMING_ERROR_CRASH_KEY_REUSED_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTestVtable {
        destroy: StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Regression test for crbug.com/580857997: finishing a stream (success,
/// decoding/validation failure, baseline compilation failure, or
/// deserialization) must schedule a non-nestable foreground task rather than
/// completing synchronously inside an API interrupt.
pub unsafe fn run_stream_finish_stream_in_api_interrupt_is_deferred(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    rt::object!(no_cache = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_native_module_cache, false));
    rt::object!(
        zone = Zone::construct(
            isolate::Isolate::allocator(isolate as *mut isolate::Isolate),
            c"RunStream_FinishStreamInApiInterruptIsDeferred".as_ptr()
        )
    );
    let mut valid_bytes = get_valid_module_bytes(zone);
    let mut cached_bytes = get_valid_compiled_module_bytes(isolate, zone, valid_bytes);
    let mut invalid_bytes = get_module_with_invalid_section(zone);
    let mut invalid_code_bytes = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    {
        let sigs = rt::room!(TestSignatures);
        rt::object!(builder = WasmModuleBuilder::construct(zone));
        WasmFunctionBuilder::emit_code(
            WasmModuleBuilder::add_function(builder, TestSignatures::v_v()),
            initializer_list::of(&[EXPR_I32_ADD as u8, EXPR_END as u8]),
        );
        WasmModuleBuilder::write_to(builder, &raw mut invalid_code_bytes);
    }
    rt::object!(success_tester = StreamTester::construct(isolate));
    // Pre-compile the functions so finish_stream() is the last finisher.
    StreamTester::on_bytes_received(
        success_tester,
        ZoneBuffer::begin(&raw const valid_bytes),
        ZoneBuffer::size(&raw const valid_bytes),
    );
    StreamTester::run_compiler_tasks(success_tester);
    check!(StreamTester::is_promise_pending(success_tester), c"success_tester.IsPromisePending()");
    rt::object!(compile_error_tester = StreamTester::construct(isolate));
    {
        // Disable lazy compilation so the invalid function body fails in
        // CompilationState rather than ValidateFunctionsStreamingJob.
        rt::object!(
            eager_compile = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_lazy_compilation, false)
        );
        StreamTester::on_bytes_received(
            compile_error_tester,
            ZoneBuffer::begin(&raw const invalid_code_bytes),
            ZoneBuffer::size(&raw const invalid_code_bytes),
        );
        StreamTester::run_compiler_tasks(compile_error_tester);
        check!(StreamTester::is_promise_pending(compile_error_tester), c"compile_error_tester.IsPromisePending()");
    }
    rt::object!(error_tester = StreamTester::construct(isolate));
    rt::object!(cached_tester = StreamTester::construct(isolate));
    StreamTester::set_has_compiled_module_bytes(cached_tester);
    rt::scoped!(unique_ptr<WasmModuleCompilation, default_delete<WasmModuleCompilation>>, interrupt_compilation = make_unique_6::<*const WasmModuleObjectCompileOptions, WasmModuleCompilation>(&WasmModuleObjectCompileOptions { builtins: CompileOptionsBuiltins::NONE as i32, imported_string_constants_module: std::ptr::null::<i8>(), source_url: string_view::new() }));
    WasmModuleCompilation::set_has_compiled_module_bytes(interrupt_compilation.arrow());
    let mut data = InterruptData {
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
    Isolate::request_interrupt(
        isolate,
        Some(|isolate: *mut Isolate, raw_data: *mut rt::c_void| {
            let i_isolate = isolate as *mut isolate::Isolate;
            check!(isolate::Isolate::is_executing_api_interrupt(i_isolate), c"i_isolate->is_executing_api_interrupt()");
            let mut d = raw_data as *mut InterruptData;
            StreamTester::finish_stream((*d).success_tester);
            check!(StreamTester::is_promise_pending((*d).success_tester), c"d->success_tester->IsPromisePending()");
            StreamTester::finish_stream((*d).compile_error_tester);
            check!(
                StreamTester::is_promise_pending((*d).compile_error_tester),
                c"d->compile_error_tester->IsPromisePending()"
            );
            StreamTester::on_bytes_received(
                (*d).error_tester,
                ZoneBuffer::begin((*d).invalid_bytes),
                ZoneBuffer::size((*d).invalid_bytes),
            );
            StreamTester::finish_stream((*d).error_tester);
            check!(StreamTester::is_promise_pending((*d).error_tester), c"d->error_tester->IsPromisePending()");
            StreamTester::on_bytes_received(
                (*d).cached_tester,
                ZoneBuffer::begin((*d).valid_bytes),
                ZoneBuffer::size((*d).valid_bytes),
            );
            StreamTester::finish_stream_with_cached_module_bytes(
                (*d).cached_tester,
                vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>((*d).cached_bytes).to_u8_vector(),
            );
            // Aborting after finish_stream_with_cached_module_bytes must be a no-op even
            // while the FinishCompilation task is still pending.
            StreamingDecoder::abort(rt::scoped(StreamTester::stream((*d).cached_tester)).0.arrow());
            check!(StreamTester::is_promise_pending((*d).cached_tester), c"d->cached_tester->IsPromisePending()");
            WasmModuleCompilation::on_bytes_received(
                (*d).interrupt_compilation,
                ZoneBuffer::begin((*d).valid_bytes),
                ZoneBuffer::size((*d).valid_bytes),
            );
            {
                rt::temp!(t, function<*const __policy_storage, *mut ModuleCachingInterface>);
                rt::temp!(t_2, function<*const __policy_storage, *mut VariantWasmModuleObject>);
                WasmModuleCompilation::finish(
                    (*d).interrupt_compilation,
                    isolate,
                    {
                        function::<*const __policy_storage, *mut ModuleCachingInterface>::construct::<
                            RunStreamFinishStreamInApiInterruptIsDeferredClosure,
                        >(
                            t.p(), RunStreamFinishStreamInApiInterruptIsDeferredClosure { d: &raw mut d }
                        );
                        t.live()
                    },
                    {
                        function::<*const __policy_storage, *mut VariantWasmModuleObject>::construct::<
                            RunStreamFinishStreamInApiInterruptIsDeferredClosure_3,
                        >(t_2.p(), RunStreamFinishStreamInApiInterruptIsDeferredClosure_3 { d });
                        t_2.live()
                    },
                );
            }
            check!(!(*d).interrupt_compilation_resolved, c"!d->interrupt_compilation_resolved");
            // Pumping nestable tasks inside the interrupt must not execute the
            // non-nestable foreground completion tasks.
            MockPlatform::execute_nested_tasks((*d).platform);
            check!(StreamTester::is_promise_pending((*d).success_tester), c"d->success_tester->IsPromisePending()");
            check!(
                StreamTester::is_promise_pending((*d).compile_error_tester),
                c"d->compile_error_tester->IsPromisePending()"
            );
            check!(StreamTester::is_promise_pending((*d).error_tester), c"d->error_tester->IsPromisePending()");
            check!(StreamTester::is_promise_pending((*d).cached_tester), c"d->cached_tester->IsPromisePending()");
            check!(!(*d).interrupt_compilation_resolved, c"!d->interrupt_compilation_resolved");
            (*d).interrupt_ran = true;
        }),
        &raw mut data as *mut rt::c_void,
    );
    StackGuard::handle_interrupts(
        isolate::Isolate::stack_guard(isolate as *mut isolate::Isolate),
        InterruptLevel::AnyEffect,
    );
    check!(data.interrupt_ran, c"data.interrupt_ran");
    check!(StreamTester::is_promise_pending(success_tester), c"success_tester.IsPromisePending()");
    check!(StreamTester::is_promise_pending(compile_error_tester), c"compile_error_tester.IsPromisePending()");
    check!(StreamTester::is_promise_pending(error_tester), c"error_tester.IsPromisePending()");
    check!(StreamTester::is_promise_pending(cached_tester), c"cached_tester.IsPromisePending()");
    check!(!data.interrupt_compilation_resolved, c"!data.interrupt_compilation_resolved");
    StreamTester::run_compiler_tasks(success_tester);
    check!(StreamTester::is_promise_fulfilled(success_tester), c"success_tester.IsPromiseFulfilled()");
    check!(StreamTester::is_promise_rejected(compile_error_tester), c"compile_error_tester.IsPromiseRejected()");
    check!(StreamTester::is_promise_rejected(error_tester), c"error_tester.IsPromiseRejected()");
    check!(StreamTester::is_promise_fulfilled(cached_tester), c"cached_tester.IsPromiseFulfilled()");
    check!(data.interrupt_compilation_resolved, c"data.interrupt_compilation_resolved");
    // Also verify that StreamTester (like v8::WasmStreaming::finish) always
    // defers completion and failure to a foreground task even when JavaScript
    // execution is allowed on the Isolate (e.g. inside Blink's
    // ScriptForbiddenScope, which does not set DisallowJavascriptExecutionScope;
    // see crbug.com/590127500).
    rt::object!(normal_success_tester = StreamTester::construct(isolate));
    StreamTester::on_bytes_received(
        normal_success_tester,
        ZoneBuffer::begin(&raw const valid_bytes),
        ZoneBuffer::size(&raw const valid_bytes),
    );
    StreamTester::run_compiler_tasks(normal_success_tester);
    check!(StreamTester::is_promise_pending(normal_success_tester), c"normal_success_tester.IsPromisePending()");
    rt::object!(normal_compile_error_tester = StreamTester::construct(isolate));
    {
        rt::object!(
            eager_compile = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_lazy_compilation, false)
        );
        StreamTester::on_bytes_received(
            normal_compile_error_tester,
            ZoneBuffer::begin(&raw const invalid_code_bytes),
            ZoneBuffer::size(&raw const invalid_code_bytes),
        );
        StreamTester::run_compiler_tasks(normal_compile_error_tester);
        check!(
            StreamTester::is_promise_pending(normal_compile_error_tester),
            c"normal_compile_error_tester.IsPromisePending()"
        );
    }
    rt::object!(normal_error_tester = StreamTester::construct(isolate));
    StreamTester::on_bytes_received(
        normal_error_tester,
        ZoneBuffer::begin(&raw const invalid_bytes),
        ZoneBuffer::size(&raw const invalid_bytes),
    );
    rt::object!(normal_cached_tester = StreamTester::construct(isolate));
    StreamTester::set_has_compiled_module_bytes(normal_cached_tester);
    StreamTester::on_bytes_received(
        normal_cached_tester,
        ZoneBuffer::begin(&raw const valid_bytes),
        ZoneBuffer::size(&raw const valid_bytes),
    );
    StreamTester::finish_stream(normal_success_tester);
    check!(StreamTester::is_promise_pending(normal_success_tester), c"normal_success_tester.IsPromisePending()");
    StreamTester::finish_stream(normal_compile_error_tester);
    check!(
        StreamTester::is_promise_pending(normal_compile_error_tester),
        c"normal_compile_error_tester.IsPromisePending()"
    );
    StreamTester::finish_stream(normal_error_tester);
    check!(StreamTester::is_promise_pending(normal_error_tester), c"normal_error_tester.IsPromisePending()");
    StreamTester::finish_stream_with_cached_module_bytes(
        normal_cached_tester,
        vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>(&raw mut cached_bytes).to_u8_vector(),
    );
    check!(StreamTester::is_promise_pending(normal_cached_tester), c"normal_cached_tester.IsPromisePending()");
    StreamTester::run_compiler_tasks(normal_success_tester);
    check!(StreamTester::is_promise_fulfilled(normal_success_tester), c"normal_success_tester.IsPromiseFulfilled()");
    check!(
        StreamTester::is_promise_rejected(normal_compile_error_tester),
        c"normal_compile_error_tester.IsPromiseRejected()"
    );
    check!(StreamTester::is_promise_rejected(normal_error_tester), c"normal_error_tester.IsPromiseRejected()");
    check!(StreamTester::is_promise_fulfilled(normal_cached_tester), c"normal_cached_tester.IsPromiseFulfilled()");
    // Conversely, WasmModuleCompilation::finish (which finishes cached-module
    // deserialization synchronously by default, see
    // TestDestroyDuringDeserializationFinish below) must still defer when
    // JavaScript execution is disallowed or inside an API interrupt.
    rt::scoped!(unique_ptr<WasmModuleCompilation, default_delete<WasmModuleCompilation>>, no_js_compilation = make_unique_6::<*const WasmModuleObjectCompileOptions, WasmModuleCompilation>(&WasmModuleObjectCompileOptions { builtins: CompileOptionsBuiltins::NONE as i32, imported_string_constants_module: std::ptr::null::<i8>(), source_url: string_view::new() }));
    WasmModuleCompilation::set_has_compiled_module_bytes(no_js_compilation.arrow());
    WasmModuleCompilation::on_bytes_received(
        no_js_compilation.arrow(),
        ZoneBuffer::begin(&raw const valid_bytes),
        ZoneBuffer::size(&raw const valid_bytes),
    );
    let mut no_js_resolved = false;
    {
        rt::object!(no_js = DisallowJavascriptExecutionScope::construct(isolate, OnFailure::THROW_ON_FAILURE));
        {
            rt::temp!(t, function<*const __policy_storage, *mut ModuleCachingInterface>);
            rt::temp!(t_2, function<*const __policy_storage, *mut VariantWasmModuleObject>);
            WasmModuleCompilation::finish(
                no_js_compilation.arrow(),
                isolate,
                {
                    function::<*const __policy_storage, *mut ModuleCachingInterface>::construct::<
                        RunStreamFinishStreamInApiInterruptIsDeferredClosure_2,
                    >(
                        t.p(),
                        RunStreamFinishStreamInApiInterruptIsDeferredClosure_2 { cached_bytes: &raw mut cached_bytes },
                    );
                    t.live()
                },
                {
                    function::<*const __policy_storage, *mut VariantWasmModuleObject>::construct::<
                        RunStreamFinishStreamInApiInterruptIsDeferredClosure_4,
                    >(
                        t_2.p(),
                        RunStreamFinishStreamInApiInterruptIsDeferredClosure_4 {
                            no_js_resolved: &raw mut no_js_resolved,
                        },
                    );
                    t_2.live()
                },
            );
        }
        check!(!no_js_resolved, c"!no_js_resolved");
    }
    MockPlatform::execute_tasks(platform);
    check!(no_js_resolved, c"no_js_resolved");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Regression test for crbug.com/580857997: finishing a stream (success,
        // decoding/validation failure, baseline compilation failure, or
        // deserialization) must schedule a non-nestable foreground task rather than
        // completing synchronously inside an API interrupt.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_finish_stream_in_api_interrupt_is_deferred(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_FINISH_STREAM_IN_API_INTERRUPT_IS_DEFERRED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_finish_stream_in_api_interrupt_is_deferred_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_FINISH_STREAM_IN_API_INTERRUPT_IS_DEFERRED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncFinishStreamInApiInterruptIsDeferred".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2227)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2227), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2227), UniquePtrStreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest>, UniquePtrStreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest>(TestFactoryImpl::<StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest>::new_streaming_compilation_test_async_finish_stream_in_api_interrupt_is_deferred_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Regression test for crbug.com/580857997: finishing a stream (success,
        // decoding/validation failure, baseline compilation failure, or
        // deserialization) must schedule a non-nestable foreground task rather than
        // completing synchronously inside an API interrupt.
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_finish_stream_in_api_interrupt_is_deferred(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_FINISH_STREAM_IN_API_INTERRUPT_IS_DEFERRED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_finish_stream_in_api_interrupt_is_deferred_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_FINISH_STREAM_IN_API_INTERRUPT_IS_DEFERRED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedFinishStreamInApiInterruptIsDeferred".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2227)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2227), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2227), UniquePtrStreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest>, UniquePtrStreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest>::new_streaming_compilation_test_single_threaded_finish_stream_in_api_interrupt_is_deferred_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptData {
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
pub struct RunStreamFinishStreamInApiInterruptIsDeferredClosure {
    pub d: *mut *mut InterruptData,
}

impl RunStreamFinishStreamInApiInterruptIsDeferredClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, caching_interface: *mut ModuleCachingInterface) {
        check!(
            CachingInterface::set_cached_compiled_module_bytes(
                caching_interface as *mut CachingInterface,
                span::<u8, *const u8>::from_r(vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>(
                    (**(*this).d).cached_bytes
                ))
            ),
            c"caching_interface.SetCachedCompiledModuleBytes( base::VectorOf(*d->cached_bytes))"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStreamFinishStreamInApiInterruptIsDeferredClosure_3 {
    pub d: *mut InterruptData,
}

impl RunStreamFinishStreamInApiInterruptIsDeferredClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, module_or_error: VariantWasmModuleObject) {
        check!(
            holds_alternative::<VariantWasmModuleObject, 0>(module_or_error),
            c"std::holds_alternative<Local<v8::WasmModuleObject>>( module_or_error)"
        );
        (*(*this).d).interrupt_compilation_resolved = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStreamFinishStreamInApiInterruptIsDeferredClosure_2 {
    pub cached_bytes: *mut ZoneBuffer,
}

impl RunStreamFinishStreamInApiInterruptIsDeferredClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, caching_interface: *mut ModuleCachingInterface) {
        check!(
            CachingInterface::set_cached_compiled_module_bytes(
                caching_interface as *mut CachingInterface,
                span::<u8, *const u8>::from_r(vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>((*this).cached_bytes))
            ),
            c"caching_interface.SetCachedCompiledModuleBytes( base::VectorOf(cached_bytes))"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStreamFinishStreamInApiInterruptIsDeferredClosure_4 {
    pub no_js_resolved: *mut bool,
}

impl RunStreamFinishStreamInApiInterruptIsDeferredClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, module_or_error: VariantWasmModuleObject) {
        check!(
            holds_alternative::<VariantWasmModuleObject, 0>(module_or_error),
            c"std::holds_alternative<Local<v8::WasmModuleObject>>( module_or_error)"
        );
        *(*this).no_js_resolved = true;
    }
}

impl StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_FINISH_STREAM_IN_API_INTERRUPT_IS_DEFERRED_TEST_VTABLE);
        // Regression test for crbug.com/580857997: finishing a stream (success,
        // decoding/validation failure, baseline compilation failure, or
        // deserialization) must schedule a non-nestable foreground task rather than
        // completing synchronously inside an API interrupt.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_FINISH_STREAM_IN_API_INTERRUPT_IS_DEFERRED_TEST_VTABLE
        );
        // Regression test for crbug.com/580857997: finishing a stream (success,
        // decoding/validation failure, baseline compilation failure, or
        // deserialization) must schedule a non-nestable foreground task rather than
        // completing synchronously inside an API interrupt.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_FINISH_STREAM_IN_API_INTERRUPT_IS_DEFERRED_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTestVtable {
        destroy: StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_FINISH_STREAM_IN_API_INTERRUPT_IS_DEFERRED_TEST_VTABLE:
    rt::Const<(rt::VTable<StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTestVtable {
            destroy: StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest::destroy,
            delete: |p0| unsafe {
                StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
            test_body: StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

rt::forward!(RunStreamFinishStreamInApiInterruptIsDeferredClosure as CallWithArgs<*mut ModuleCachingInterface, ()>: call(this: *const Self, caching_interface: *mut ModuleCachingInterface) = Self::call);
rt::forward!(RunStreamFinishStreamInApiInterruptIsDeferredClosure_3 as CallWithArgs<VariantWasmModuleObject, ()>: call(this: *const Self, module_or_error: VariantWasmModuleObject) = Self::call);
rt::forward!(RunStreamFinishStreamInApiInterruptIsDeferredClosure_2 as CallWithArgs<*mut ModuleCachingInterface, ()>: call(this: *const Self, caching_interface: *mut ModuleCachingInterface) = Self::call);
rt::forward!(RunStreamFinishStreamInApiInterruptIsDeferredClosure_4 as CallWithArgs<VariantWasmModuleObject, ()>: call(this: *const Self, module_or_error: VariantWasmModuleObject) = Self::call);

pub unsafe fn run_stream_test_destroy_during_deserialization_finish(
    platform: *mut MockPlatform,
    isolate: *mut Isolate,
) {
    rt::object!(no_cache = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_native_module_cache, false));
    rt::object!(
        zone = Zone::construct(
            isolate::Isolate::allocator(isolate as *mut isolate::Isolate),
            c"RunStream_TestDestroyDuringDeserializationFinish".as_ptr()
        )
    );
    let wire_bytes = get_valid_module_bytes(zone);
    let mut module_bytes = get_valid_compiled_module_bytes(isolate, zone, wire_bytes);
    rt::scoped!(unique_ptr<WasmModuleCompilation, default_delete<WasmModuleCompilation>>, compilation = make_unique_6::<*const WasmModuleObjectCompileOptions, WasmModuleCompilation>(&WasmModuleObjectCompileOptions { builtins: CompileOptionsBuiltins::NONE as i32, imported_string_constants_module: std::ptr::null::<i8>(), source_url: string_view::new() }));
    WasmModuleCompilation::set_has_compiled_module_bytes(compilation.arrow());
    WasmModuleCompilation::on_bytes_received(
        compilation.arrow(),
        ZoneBuffer::begin(&raw const wire_bytes),
        ZoneBuffer::size(&raw const wire_bytes),
    );
    let mut resolved = false;
    {
        rt::temp!(t, function<*const __policy_storage, *mut ModuleCachingInterface>);
        rt::temp!(t_2, function<*const __policy_storage, *mut VariantWasmModuleObject>);
        WasmModuleCompilation::finish(
            compilation.arrow(),
            isolate,
            {
                function::<*const __policy_storage, *mut ModuleCachingInterface>::construct::<
                    RunStreamTestDestroyDuringDeserializationFinishClosure,
                >(
                    t.p(),
                    RunStreamTestDestroyDuringDeserializationFinishClosure { module_bytes: &raw mut module_bytes },
                );
                t.live()
            },
            {
                function::<*const __policy_storage, *mut VariantWasmModuleObject>::construct::<
                    RunStreamTestDestroyDuringDeserializationFinishClosure_2,
                >(
                    t_2.p(),
                    RunStreamTestDestroyDuringDeserializationFinishClosure_2 {
                        resolved: &raw mut resolved,
                        compilation: &raw mut compilation,
                    },
                );
                t_2.live()
            },
        );
    }
    check!(resolved, c"resolved");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_destroy_during_deserialization_finish(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_DESTROY_DURING_DESERIALIZATION_FINISH_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_destroy_during_deserialization_finish_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_DESTROY_DURING_DESERIALIZATION_FINISH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestDestroyDuringDeserializationFinish".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2426)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2426), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2426), UniquePtrStreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest>, UniquePtrStreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest>::new_streaming_compilation_test_async_test_destroy_during_deserialization_finish_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.memory_balancer.to_bool() {
            return;
        }
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let isolate = WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            reduced_tiering_budget = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 1)
        );
        run_stream_test_destroy_during_deserialization_finish(
            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin),
            isolate,
        );
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESTROY_DURING_DESERIALIZATION_FINISH_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_destroy_during_deserialization_finish_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESTROY_DURING_DESERIALIZATION_FINISH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedTestDestroyDuringDeserializationFinish".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2426)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2426), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".as_ptr(), 2426), UniquePtrStreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest>, UniquePtrStreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest>::new_streaming_compilation_test_single_threaded_test_destroy_during_deserialization_finish_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStreamTestDestroyDuringDeserializationFinishClosure {
    pub module_bytes: *mut ZoneBuffer,
}

impl RunStreamTestDestroyDuringDeserializationFinishClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, caching_interface: *mut ModuleCachingInterface) {
        check!(
            CachingInterface::set_cached_compiled_module_bytes(
                caching_interface as *mut CachingInterface,
                span::<u8, *const u8>::from_r(vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>((*this).module_bytes))
            ),
            c"caching_interface.SetCachedCompiledModuleBytes( base::VectorOf(module_bytes))"
        );
        // Allocate and fill a buffer of sizeof(StreamingDecoder) after
        // {finish_compile} has dropped {AsyncCompileJob::stream} and
        // {resolution_callback} has destroyed {compilation}.
        rt::scoped!(UniquePtrArray_2<[u8; 0], *mut u8>, overwrite = make_unique_with_n::<u8>(size_of::<StreamingDecoder>()));
        rt::memset_inline(overwrite.get() as *mut rt::c_void, 0xaai32, size_of::<StreamingDecoder>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStreamTestDestroyDuringDeserializationFinishClosure_2 {
    pub resolved: *mut bool,
    pub compilation: *mut unique_ptr<WasmModuleCompilation, default_delete<WasmModuleCompilation>>,
}

impl RunStreamTestDestroyDuringDeserializationFinishClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, module_or_error: VariantWasmModuleObject) {
        check!(
            holds_alternative::<VariantWasmModuleObject, 0>(module_or_error),
            c"std::holds_alternative<Local<v8::WasmModuleObject>>( module_or_error)"
        );
        *(*this).resolved = true;
        unique_ptr::<WasmModuleCompilation, default_delete<WasmModuleCompilation>>::reset::<()>(
            (*this).compilation,
            std::ptr::null_mut::<WasmModuleCompilation>(),
        );
    }
}

impl StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_DESTROY_DURING_DESERIALIZATION_FINISH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESTROY_DURING_DESERIALIZATION_FINISH_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_DESTROY_DURING_DESERIALIZATION_FINISH_TEST_VTABLE: rt::Const<(
    rt::VTable<StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTestVtable {
        destroy: StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest::destroy,
        delete: |p0| unsafe {
            StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTestVtable {
    pub destroy: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest),
    pub delete: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest),
    pub set_up: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest),
    pub tear_down: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest),
    pub test_body: unsafe fn(*mut StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest),
    pub setup: unsafe fn(
        *mut StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESTROY_DURING_DESERIALIZATION_FINISH_TEST_VTABLE:
    rt::Const<(rt::VTable<StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTestVtable {
            destroy: StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest::destroy,
            delete: |p0| unsafe {
                StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
            test_body: StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

rt::forward!(RunStreamTestDestroyDuringDeserializationFinishClosure as CallWithArgs<*mut ModuleCachingInterface, ()>: call(this: *const Self, caching_interface: *mut ModuleCachingInterface) = Self::call);
rt::forward!(RunStreamTestDestroyDuringDeserializationFinishClosure_2 as CallWithArgs<VariantWasmModuleObject, ()>: call(this: *const Self, module_or_error: VariantWasmModuleObject) = Self::call);
