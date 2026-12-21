// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/streaming-compilation-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::imports::strcmp;
use crate::include::v8_initialization;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_callbacks::CrashKeySize;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_isolate::{CreateParams, DisallowJavascriptExecutionScope, Isolate, IsolateScope, OnFailure};
use crate::include::v8_local_handle::{HandleScope, MaybeLocal};
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTask, JobHandle, JobTask, PageAllocator, Platform,
    ScopedBlockingCall, ScopedBoostablePriority, Task, TaskPriority, TaskRunner, ThreadIsolatedAllocator,
    TracingController,
};
use crate::include::v8_primitive::String;
use crate::include::v8_profiler::{
    CpuProfileSource, CpuProfiler, CpuProfilingLoggingMode, CpuProfilingMode, CpuProfilingNamingMode,
    CpuProfilingOptions,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_wasm::{
    CompileOptionsBuiltins, ModuleCachingInterface, WasmModuleCompilation, WasmModuleObjectCompileOptions,
};
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, __cxx_atomic_base_impl};
use crate::lib::compare::{CmpUnspecifiedParam, gt_strong_ordering_2};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::list::{__list_const_iterator, list, ne};
use crate::lib::memory::{
    DefaultDeleteArray, NewWithIsolateAndState, NewWithTask, UniquePtrArray,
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
    UniquePtrStreamingCompilationTestSingleThreadedTierDownWithErrorTest, allocator, default_delete, make_shared,
    make_shared_with_4_args, make_unique, make_unique_with_args_move, make_unique_with_n, shared_ptr, unique_ptr,
};
use crate::lib::queue::QueueTask;
use crate::lib::source_location::source_location;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::unordered_set::UnorderedSetMockJobHandle_2;
use crate::lib::utility::{PairTask, PairWasmCodeVector};
use crate::lib::variant::{VariantWasmModuleObject, holds_alternative};
use crate::lib::vector::{VectorWasmExportedFunction, vector};
use crate::src::base::logging::{
    check, check_eq, check_le, check_lt, check_lt_2, check_not_null, check_with_msg, cmp_ge_impl, unreachable, v8_fatal,
};
use crate::src::base::macros::arraysize;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::vector::{Vector, vector_of};
use crate::src::codegen::machine_type::MachineType;
use crate::src::execution::isolate;
use crate::src::execution::execution::Execution;
use crate::src::execution::stack_guard::InterruptLevel;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, indirect_handle_with_isolate};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::new_default_job_handle;
use crate::src::objects::casting::cast;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::union::JSAny;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::printf;
use crate::src::wasm::module_compiler::trigger_tier_up;
use crate::src::wasm::module_decoder::decode_wasm_module;
use crate::src::wasm::streaming_decoder::{CachingInterface, StreamingDecoder};
use crate::src::wasm::value_type::WASM_VOID;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::{
    CODE_SECTION_CODE, DATA_SECTION_CODE, EXPORT_SECTION_CODE, EXTERNAL_FUNCTION, FUNCTION_SECTION_CODE, I32_CODE,
    NameSectionKindCode, TYPE_SECTION_CODE, UNKNOWN_SECTION_CODE, WASM_FUNCTION_TYPE_CODE, WASM_MAGIC, WASM_VERSION,
};
use crate::src::wasm::wasm_engine::{CompilationResultResolver, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_module_builder::{ImportEncoding, WasmModuleBuilder, ZoneBuffer};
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
use crate::test_::unittests::copies::lib::memory::make_unique_wasm_module_compilation;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_276_VALUE, SOURCE_LOCATION_IMPL_36_VALUE, SOURCE_LOCATION_IMPL_533_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin;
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
    pub no_stress_concurrent_allocation: FlagScope<bool>,
    pub task_runner: shared_ptr<MockPlatformMockTaskRunner>,
    pub job_handles: UnorderedSetMockJobHandle_2,
}

rt::derives!(MockPlatform, base: Platform);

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
        let _lock_scope = rt::scoped(MutexGuard::new(self.tasks_lock.p()));
        self.non_nestable_tasks.push(task.p());
    }

    #[inline]
    pub unsafe fn post_delayed_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        let _lock_scope = rt::scoped(MutexGuard::new(self.tasks_lock.p()));
        self.delayed_tasks.emplace_back_time_ticks(
            task.p(),
            Ptr::to(&mut TimeTicks::now().add(TimeDelta::from_seconds_d(delay_in_seconds))),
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
        self.post_delayed_task(
            unique_ptr::new_move(task.p()),
            delay_in_seconds,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_533_VALUE.p() }),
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

    /// The test must call this repeatedly if delayed tasks were posted, until
    /// all such tasks have been executed.
    #[inline]
    pub unsafe fn execute_tasks(&self) {
        self.execute_tasks_impl(/* include_non_nestable */ true);
    }

    #[inline]
    pub unsafe fn execute_nested_tasks(&self) {
        self.execute_tasks_impl(/* include_non_nestable */ false);
    }

    #[inline]
    pub unsafe fn execute_tasks_impl(&self, include_non_nestable: bool) {
        rt::scoped!(QueueTask, tasks = QueueTask::new());
        loop {
            {
                let _lock_scope = rt::scoped(MutexGuard::new(self.tasks_lock.p()));
                tasks.swap(self.tasks.p());
                if include_non_nestable {
                    while !self.non_nestable_tasks.empty() {
                        tasks.push(self.non_nestable_tasks.front::<64>());
                        self.non_nestable_tasks.pop::<64>();
                    }
                }
                // Move all delayed tasks which are ready for execution to {tasks}.
                let now = TimeTicks::now();
                let mut it = self.delayed_tasks.begin_mut();
                let end = self.delayed_tasks.end_mut();
                while ne(it, end) {
                    if gt_strong_ordering_2(it.second.cmp(now.base), CmpUnspecifiedParam { _empty: 0 }) {
                        it.inc();
                        continue;
                    }
                    tasks.push(it.first.p());
                    it = self.delayed_tasks.erase::<()>(__list_const_iterator::from___list_iterator(it));
                }
            }
            // Stop if there are no tasks to execute. Otherwise execute the tasks,
            // then check again.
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
    pub unsafe fn is_active(&self) -> bool { self.orig_handle.is_active() }

    #[inline]
    pub unsafe fn is_valid(&self) -> bool { self.orig_handle.is_valid() }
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
        self.no_stress_concurrent_allocation.construct(V8_FLAGS.p().stress_concurrent_allocation.p(), false);
        self.m().task_runner = make_shared::<MockPlatformMockTaskRunner>();
        self.m().job_handles = UnorderedSetMockJobHandle_2::new();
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
        self.no_stress_concurrent_allocation.destroy();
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
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_276_VALUE.p() }),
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
        self.task_runner.post_delayed_task(
            unique_ptr::new_move(task.p()),
            delay_in_seconds,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_36_VALUE.p() }),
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

    #[inline]
    pub unsafe fn execute_nested_tasks(&self) { self.task_runner.execute_nested_tasks(); }
}

impl MockPlatformMockTaskRunner {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<TaskRunner>().m() = TaskRunner::new();
        self.m().vptr = Ptr::new(rt::table!(MOCK_PLATFORM_MOCK_TASK_RUNNER_VTABLE));
        self.tasks_lock.construct();
        self.m().tasks = QueueTask::new();
        self.m().non_nestable_tasks = QueueTask::new();
        self.delayed_tasks.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.delayed_tasks.destroy::<()>();
        self.non_nestable_tasks.destroy::<64, 64>();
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
pub enum CompilationState {
    Pending,
    Finished,
    Failed,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResolver {
    pub base: CompilationResultResolver,
    pub isolate: Ptr<isolate::Isolate>,
    pub state: Ptr<CompilationState>,
    pub error_message: Ptr<string>,
    pub module_object: Ptr<Handle_2<WasmModuleObject>>,
}

rt::derives!(TestResolver, base: CompilationResultResolver);

impl TestResolver {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<TestResolverVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CompilationResultResolver::destroy(self); }

    #[inline]
    pub unsafe fn new(
        isolate: Ptr<isolate::Isolate>,
        state: Ptr<CompilationState>,
        error_message: Ptr<string>,
        module_object: Ptr<Handle_2<WasmModuleObject>>,
    ) -> Self {
        let mut this = Self { base: CompilationResultResolver::new(), isolate, state, error_message, module_object };
        this.vptr = Ptr::new(rt::table!(TEST_RESOLVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn on_compilation_succeeded(&self, module: DirectHandle<WasmModuleObject>) {
        *self.state.m() = CompilationState::Finished;
        *self.module_object.m() = self.isolate.global_handles().create(module.deref());
    }

    #[inline]
    pub unsafe fn on_compilation_failed(&self, error_reason: DirectHandle<JSAny, Handle<JSAny>>) {
        *self.state.m() = CompilationState::Failed;
        let str_ = Object::to_string_js_any_direct_handle(self.isolate, error_reason).to_handle_checked();
        self.error_message.assign_str(rt::scoped(str_.to_c_string(Ptr::null())).0.get());
        // Print the error message, for easier debugging on tests that unexpectedly
        // fail compilation.
        printf(c"Compilation failed: %s\n".p(), rt::va!(self.error_message.c_str()));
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
    type_info: ptr::null(),
    slots: TestResolverVtable {
        on_compilation_succeeded: |p0, p1| unsafe { (*p0).on_compilation_succeeded(rt::same_bytes(p1)) },
        on_compilation_failed: |p0, p1| unsafe { (*p0).on_compilation_failed(rt::same_bytes(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(TestResolver as NewWithIsolateAndState<Ptr<isolate::Isolate>, Ptr<CompilationState>, Ptr<string>, Ptr<Handle_2<WasmModuleObject>>>: new(isolate: Ptr<isolate::Isolate>, state: Ptr<CompilationState>, error_message: Ptr<string>, module_object: Ptr<Handle_2<WasmModuleObject>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamTester {
    pub allocator: AccountingAllocator,
    pub zone: Zone,
    pub state: CompilationState,
    pub error_message: string,
    /// This is always a global handle.
    pub module_object: Handle_2<WasmModuleObject>,
    pub stream: shared_ptr<StreamingDecoder>,
}

impl StreamTester {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.stream.destroy();
        self.error_message.destroy();
        self.zone.destroy();
        self.allocator.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.allocator.construct();
        self.zone.construct(self.allocator.p(), c"StreamTester".p());
        self.m().state = CompilationState::Pending;
        self.m().error_message = string::new();
        self.m().module_object = Handle_2::<WasmModuleObject>::new();
        self.m().stream = <shared_ptr<StreamingDecoder>>::new();
        let i_isolate = isolate.cast::<isolate::Isolate>();
        let features = WasmEnabledFeatures::from_isolate(i_isolate);
        self.stream.assign_move(Ptr::to(
            &mut rt::scoped(
                get_wasm_engine().start_streaming_compilation(
                    features,
                    Ptr::to(&mut rt::scoped(CompileTimeImports::new()).0),
                    c"WebAssembly.compileStreaming()".p(),
                    shared_ptr::from_shared_ptr(Ptr::to(
                        &mut rt::scoped(make_shared_with_4_args::<
                            TestResolver,
                            Ptr<CompilationState>,
                            Ptr<string>,
                            Ptr<Handle_2<WasmModuleObject>>,
                            _,
                            _,
                            _,
                            _,
                            Ptr<isolate::Isolate>,
                        >(
                            i_isolate, self.state.p(), self.error_message.p(), self.module_object.p()
                        ))
                        .0,
                    )),
                ),
            )
            .0,
        ));
        self.stream.initialize_isolate_specific_info(i_isolate);
    }

    #[inline]
    pub unsafe fn stream(&self) -> shared_ptr<StreamingDecoder> { shared_ptr::new_copy(self.stream) }

    /// Compiled module object, valid after successful compile.
    #[inline]
    pub unsafe fn module_object(&self) -> DirectHandle<WasmModuleObject> {
        check!(!self.module_object.base.is_null(), c"!module_object_.is_null()");
        DirectHandle::from_handle(self.module_object)
    }

    /// Compiled native module, valid after successful compile.
    #[inline]
    pub unsafe fn native_module(&self) -> CppGCManagedPtr<NativeModule> { self.module_object().native_module() }

    /// Run all compiler tasks, both foreground and background tasks.
    #[inline]
    pub unsafe fn run_compiler_tasks(&self) { V8::get_current_platform().cast::<MockPlatform>().execute_tasks(); }

    #[inline]
    pub unsafe fn is_promise_fulfilled(&self) -> bool { matches!(self.state, CompilationState::Finished) }

    #[inline]
    pub unsafe fn is_promise_rejected(&self) -> bool { matches!(self.state, CompilationState::Failed) }

    #[inline]
    pub unsafe fn is_promise_pending(&self) -> bool { matches!(self.state, CompilationState::Pending) }

    #[inline]
    pub unsafe fn on_bytes_received(&self, start: Ptr<u8>, length: usize) {
        self.stream.on_bytes_received(Vector::with_data(start, length));
    }

    #[inline]
    pub unsafe fn finish_stream(&self) {
        self.stream.finish(
            Ptr::to(&mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0),
            false,
        );
    }

    #[inline]
    pub unsafe fn finish_stream_with_cached_module_bytes(&self, cached_bytes: Vector<u8>) {
        self.stream.finish(
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut ModuleCachingInterface>>(rt::function!(
                    move |caching_interface: Ptr<ModuleCachingInterface>| {
                        caching_interface
                            .cast::<CachingInterface>()
                            .set_cached_compiled_module_bytes(span::from_value(cached_bytes));
                    }
                ))
                .0,
            ),
            false,
        );
    }

    #[inline]
    pub unsafe fn set_has_compiled_module_bytes(&self) { self.stream.set_has_compiled_module_bytes(); }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone.p() }

    #[inline]
    pub unsafe fn error_message(&self) -> Ptr<string> { self.error_message.p() }
}

impl rt::Destroy for StreamTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut StreamTester) { StreamTester::destroy(&*this) }
}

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

pub static EXPORT_NAMES: rt::Const<[Ptr<i8>; 3]> =
    rt::Const::new([Ptr::new(c"a".as_ptr()), Ptr::new(c"b".as_ptr()), Ptr::new(c"c".as_ptr())]);

/// Create a valid module with 3 functions.
pub unsafe fn get_valid_module_bytes(zone: Ptr<Zone>) -> ZoneBuffer {
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    let sigs = rt::room!(TestSignatures);
    rt::object!(builder = WasmModuleBuilder::construct(zone));
    let mut i: u8 = 0;
    for export_name in rt::values_in(EXPORT_NAMES.p()) {
        let f = builder.add_function(TestSignatures::i_iii());
        f.emit_code(initializer_list::of(&[EXPR_LOCAL_GET as u8, i, EXPR_END as u8]));
        i = i.wrapping_add(1);
        let _cmp = cmp_ge_impl(3, i);
        rt::check!(_cmp, v8_fatal, c"3 >= ++i");
        builder.add_export(string_view::from_value(export_name), f);
    }
    builder.write_to(buffer.p());
    buffer
}

/// Create the same valid module as above and serialize it to test streaming
/// with compiled module caching.
pub unsafe fn get_valid_compiled_module_bytes(
    isolate: Ptr<Isolate>,
    zone: Ptr<Zone>,
    wire_bytes: ZoneBuffer,
) -> ZoneBuffer {
    // Use a tester to compile to a NativeModule.
    rt::object!(tester = StreamTester::construct(isolate));
    tester.on_bytes_received(wire_bytes.begin(), wire_bytes.size());
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_fulfilled(), c"tester.IsPromiseFulfilled()");
    rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = tester.native_module());
    rt::check!(!native_module.eq(Ptr::null()), v8_fatal, c"(native_module) != nullptr");
    let i_isolate = isolate.cast::<isolate::Isolate>();
    rt::scoped!(VectorWasmExportedFunction, exported_functions = VectorWasmExportedFunction::new());
    {
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(i_isolate, c"GetValidCompiledModuleBytes".p()));
        let instance = get_wasm_engine()
            .sync_instantiate(
                i_isolate,
                thrower.p(),
                tester.module_object(),
                MaybeDirectHandle::new(),
                MaybeDirectHandle::new(),
            )
            .to_handle_checked();
        check!(!thrower.error(), c"!thrower.error()");
        // Call the exported functions repeatedly until they are all tiered up.
        for export_name in rt::values_in(EXPORT_NAMES.p()) {
            exported_functions.push_back_move(indirect_handle_with_isolate(
                get_exported_function(i_isolate, instance, export_name).to_handle_checked(),
                i_isolate,
            ));
        }
    }
    loop {
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        rt::scoped!(
            vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>,
            all_code = {
                rt::object!(PairWasmCodeVector, t = native_module.arrow_mut().snapshot_code_table());
                vector::new_move(t.first.p())
            }
        );
        if all_of_wasm_code(all_code.begin_mut(), all_code.end_mut(), |code: Ptr<WasmCode>| {
            !code.is_null() && matches!(code.tier(), ExecutionTier::Turbofan)
        }) {
            break;
        }
        let begin = exported_functions.begin_mut();
        let end = exported_functions.end_mut();
        while !eq_wrap_iter(begin, end) {
            let exported_function = <DirectHandle<WasmExportedFunction>>::from_handle(*begin.deref());
            let return_value = DirectHandle::<Object, Handle<Object>>::from_handle(
                Execution::call(
                    i_isolate,
                    DirectHandle::from_direct_handle_wasm_exported_function(exported_function),
                    DirectHandle::from_handle_undefined(i_isolate.factory().undefined_value()),
                    Vector::new(),
                )
                .to_handle_checked_2(),
            );
            check!(is_smi_object(return_value.deref_object()), c"IsSmi(*return_value)");
            check_eq!(
                0,
                cast::<Smi, Object, _, TaggedSmi>(return_value.deref_object()).value(),
                c"0 == Cast<Smi>(*return_value).value()"
            );
            begin.inc();
        }
        tester.run_compiler_tasks();
    }
    // Serialize the NativeModule.
    rt::object!(serializer = WasmSerializer::construct(native_module.raw()));
    let size = serializer.get_serialized_native_module_size();
    rt::scoped!(vector<u8, allocator<u8>>, buffer = vector::<u8, allocator<u8>>::with_n(size));
    check!(
        serializer.serialize_native_module(vector_of(buffer.p())),
        c"serializer.SerializeNativeModule(base::VectorOf(buffer))"
    );
    let result = ZoneBuffer::new(zone, size);
    result.write(buffer.data_mut(), size);
    result
}

/// Test that all bytes arrive before doing any compilation. finish_stream is
/// called immediately.
pub unsafe fn run_stream_test_all_bytes_arrive_immediately_stream_finishes_first(
    platform: Ptr<MockPlatform>,
    isolate: Ptr<Isolate>,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let buffer = get_valid_module_bytes(tester.zone());
    tester.on_bytes_received(buffer.begin(), rt::ptr_diff(buffer.end(), buffer.begin()) as usize);
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_fulfilled(), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest {
    pub unsafe fn test_body(&self) {
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called immediately.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_all_bytes_arrive_immediately_stream_finishes_first(self.mock_platform(), isolate);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestAllBytesArriveImmediatelyStreamFinishesFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 476)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 476), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 476), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest>::new_streaming_compilation_test_async_test_all_bytes_arrive_immediately_stream_finishes_first_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest {
    pub unsafe fn test_body(&self) {
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called immediately.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_all_bytes_arrive_immediately_stream_finishes_first(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ALL_BYTES_ARRIVE_IMMEDIATELY_STREAM_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_all_bytes_arrive_immediately_stream_finishes_first_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ALL_BYTES_ARRIVE_IMMEDIATELY_STREAM_FINISHES_FIRST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 476)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 476), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 476), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest>::new_streaming_compilation_test_single_threaded_test_all_bytes_arrive_immediately_stream_finishes_first_test())).0).release().cast())
    };
}

impl StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_ALL_BYTES_ARRIVE_IMMEDIATELY_STREAM_FINISHES_FIRST_TEST_VTABLE
        ));
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called immediately.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ALL_BYTES_ARRIVE_IMMEDIATELY_STREAM_FINISHES_FIRST_TEST_VTABLE));
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called immediately.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
        type_info: ptr::null(),
        slots: StreamingCompilationTestAsyncTestAllBytesArriveImmediatelyStreamFinishesFirstTestVtable {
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
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: StreamingCompilationTestSingleThreadedTestAllBytesArriveImmediatelyStreamFinishesFirstTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut WithMockPlatformMixin).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

/// Test that all bytes arrive before doing any compilation. finish_stream is
/// called after the compilation is done.
pub unsafe fn run_stream_test_all_bytes_arrive_aot_compiler_finishes_first(
    platform: Ptr<MockPlatform>,
    isolate: Ptr<Isolate>,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let buffer = get_valid_module_bytes(tester.zone());
    tester.on_bytes_received(buffer.begin(), rt::ptr_diff(buffer.end(), buffer.begin()) as usize);
    tester.run_compiler_tasks();
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_fulfilled(), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest {
    pub unsafe fn test_body(&self) {
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called after the compilation is done.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_all_bytes_arrive_aot_compiler_finishes_first(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ALL_BYTES_ARRIVE_AOT_COMPILER_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_all_bytes_arrive_aot_compiler_finishes_first_test_test_info()
{
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ALL_BYTES_ARRIVE_AOT_COMPILER_FINISHES_FIRST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestAllBytesArriveAOTCompilerFinishesFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 490)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 490), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 490), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest>::new_streaming_compilation_test_async_test_all_bytes_arrive_aot_compiler_finishes_first_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest {
    pub unsafe fn test_body(&self) {
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called after the compilation is done.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_all_bytes_arrive_aot_compiler_finishes_first(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ALL_BYTES_ARRIVE_AOT_COMPILER_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_all_bytes_arrive_aot_compiler_finishes_first_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ALL_BYTES_ARRIVE_AOT_COMPILER_FINISHES_FIRST_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestAllBytesArriveAOTCompilerFinishesFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 490)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 490), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 490), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest>::new_streaming_compilation_test_single_threaded_test_all_bytes_arrive_aot_compiler_finishes_first_test())).0).release().cast())
    };
}

impl StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_ALL_BYTES_ARRIVE_AOT_COMPILER_FINISHES_FIRST_TEST_VTABLE
        ));
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called after the compilation is done.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ALL_BYTES_ARRIVE_AOT_COMPILER_FINISHES_FIRST_TEST_VTABLE
        ));
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called after the compilation is done.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestAllBytesArriveAOTCompilerFinishesFirstTestVtable {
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
        type_info: ptr::null(),
        slots: StreamingCompilationTestSingleThreadedTestAllBytesArriveAOTCompilerFinishesFirstTestVtable {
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

pub unsafe fn get_function_offset(isolate: Ptr<isolate::Isolate>, bytes: Vector<u8>, index: usize) -> usize {
    let mut unused_detected_features = WasmDetectedFeatures::new();
    rt::object!(
        Result<shared_ptr<WasmModule>>,
        result = decode_wasm_module(WasmEnabledFeatures::all(), bytes, false, unused_detected_features.p())
    );
    check!(result.ok(), c"result.ok()");
    let func = result.value().functions.index_mut(index);
    func.code.offset() as usize
}

/// Test that some functions come in the beginning, some come after some
/// functions already got compiled.
pub unsafe fn run_stream_test_cut_after_one_function_stream_finishes_first(
    platform: Ptr<MockPlatform>,
    isolate: Ptr<Isolate>,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut buffer = get_valid_module_bytes(tester.zone());
    let i_isolate = isolate.cast::<isolate::Isolate>();
    let offset = get_function_offset(i_isolate, vector_of(buffer.p()).to_vector(), 1);
    tester.on_bytes_received(buffer.begin(), offset);
    tester.run_compiler_tasks();
    check!(tester.is_promise_pending(), c"tester.IsPromisePending()");
    tester.on_bytes_received(buffer.begin().add(offset), buffer.size().wrapping_sub(offset));
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_fulfilled(), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest {
    pub unsafe fn test_body(&self) {
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_cut_after_one_function_stream_finishes_first(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_CUT_AFTER_ONE_FUNCTION_STREAM_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_cut_after_one_function_stream_finishes_first_test_test_info()
{
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_CUT_AFTER_ONE_FUNCTION_STREAM_FINISHES_FIRST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestCutAfterOneFunctionStreamFinishesFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 515)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 515), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 515), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest>::new_streaming_compilation_test_async_test_cut_after_one_function_stream_finishes_first_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest {
    pub unsafe fn test_body(&self) {
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_cut_after_one_function_stream_finishes_first(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_CUT_AFTER_ONE_FUNCTION_STREAM_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_cut_after_one_function_stream_finishes_first_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_CUT_AFTER_ONE_FUNCTION_STREAM_FINISHES_FIRST_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestCutAfterOneFunctionStreamFinishesFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 515)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 515), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 515), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest>::new_streaming_compilation_test_single_threaded_test_cut_after_one_function_stream_finishes_first_test())).0).release().cast())
    };
}

impl StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_CUT_AFTER_ONE_FUNCTION_STREAM_FINISHES_FIRST_TEST_VTABLE
        ));
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_CUT_AFTER_ONE_FUNCTION_STREAM_FINISHES_FIRST_TEST_VTABLE
        ));
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestCutAfterOneFunctionStreamFinishesFirstTestVtable {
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
        type_info: ptr::null(),
        slots: StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionStreamFinishesFirstTestVtable {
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

/// Test that some functions come in the beginning, some come after some
/// functions already got compiled. Call finish_stream after the compilation is
/// done.
pub unsafe fn run_stream_test_cut_after_one_function_compiler_finishes_first(
    platform: Ptr<MockPlatform>,
    isolate: Ptr<Isolate>,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut buffer = get_valid_module_bytes(tester.zone());
    let i_isolate = isolate.cast::<isolate::Isolate>();
    let offset = get_function_offset(i_isolate, vector_of(buffer.p()).to_vector(), 1);
    tester.on_bytes_received(buffer.begin(), offset);
    tester.run_compiler_tasks();
    check!(tester.is_promise_pending(), c"tester.IsPromisePending()");
    tester.on_bytes_received(buffer.begin().add(offset), buffer.size().wrapping_sub(offset));
    tester.run_compiler_tasks();
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_fulfilled(), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest {
    pub unsafe fn test_body(&self) {
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled. Call finish_stream after the compilation is
        // done.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_cut_after_one_function_compiler_finishes_first(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_CUT_AFTER_ONE_FUNCTION_COMPILER_FINISHES_FIRST_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_cut_after_one_function_compiler_finishes_first_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_CUT_AFTER_ONE_FUNCTION_COMPILER_FINISHES_FIRST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestCutAfterOneFunctionCompilerFinishesFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 533)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 533), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 533), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest>::new_streaming_compilation_test_async_test_cut_after_one_function_compiler_finishes_first_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest {
    pub unsafe fn test_body(&self) {
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled. Call finish_stream after the compilation is
        // done.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_cut_after_one_function_compiler_finishes_first(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_CUT_AFTER_ONE_FUNCTION_COMPILER_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_cut_after_one_function_compiler_finishes_first_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_CUT_AFTER_ONE_FUNCTION_COMPILER_FINISHES_FIRST_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestCutAfterOneFunctionCompilerFinishesFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 533)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 533), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 533), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest>::new_streaming_compilation_test_single_threaded_test_cut_after_one_function_compiler_finishes_first_test())).0).release().cast())
    };
}

impl StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_CUT_AFTER_ONE_FUNCTION_COMPILER_FINISHES_FIRST_TEST_VTABLE
        ));
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled. Call finish_stream after the compilation is
        // done.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_CUT_AFTER_ONE_FUNCTION_COMPILER_FINISHES_FIRST_TEST_VTABLE
        ));
        // Test that some functions come in the beginning, some come after some
        // functions already got compiled. Call finish_stream after the compilation is
        // done.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestCutAfterOneFunctionCompilerFinishesFirstTestVtable {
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
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: StreamingCompilationTestSingleThreadedTestCutAfterOneFunctionCompilerFinishesFirstTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut WithMockPlatformMixin).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

/// Create a module with an invalid global section.
pub unsafe fn get_module_with_invalid_section(zone: Ptr<Zone>) -> ZoneBuffer {
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    let sigs = rt::room!(TestSignatures);
    rt::object!(builder = WasmModuleBuilder::construct(zone));
    // Add an invalid global to the module. The decoder will fail there.
    builder.add_global(WASM_VOID.to_value_type(), true, WasmInitExpr::global_get(12));
    let f = builder.add_function(TestSignatures::i_iii());
    f.emit_code(initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_END as u8]));
    let f = builder.add_function(TestSignatures::i_iii());
    f.emit_code(initializer_list::of(&[EXPR_LOCAL_GET as u8, 1, EXPR_END as u8]));
    let f = builder.add_function(TestSignatures::i_iii());
    f.emit_code(initializer_list::of(&[EXPR_LOCAL_GET as u8, 2, EXPR_END as u8]));
    builder.write_to(buffer.p());
    buffer
}

/// Test an error in a section, found by the ModuleDecoder.
pub unsafe fn run_stream_test_error_in_section_stream_finishes_first(
    platform: Ptr<MockPlatform>,
    isolate: Ptr<Isolate>,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let buffer = get_module_with_invalid_section(tester.zone());
    tester.on_bytes_received(buffer.begin(), rt::ptr_diff(buffer.end(), buffer.begin()) as usize);
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_rejected(), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest {
    pub unsafe fn test_body(&self) {
        // Test an error in a section, found by the ModuleDecoder.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_error_in_section_stream_finishes_first(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_STREAM_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_error_in_section_stream_finishes_first_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_STREAM_FINISHES_FIRST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestErrorInSectionStreamFinishesFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 573)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 573), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 573), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest>::new_streaming_compilation_test_async_test_error_in_section_stream_finishes_first_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest {
    pub unsafe fn test_body(&self) {
        // Test an error in a section, found by the ModuleDecoder.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_error_in_section_stream_finishes_first(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_STREAM_FINISHES_FIRST_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_error_in_section_stream_finishes_first_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_STREAM_FINISHES_FIRST_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestErrorInSectionStreamFinishesFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 573)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 573), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 573), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest>::new_streaming_compilation_test_single_threaded_test_error_in_section_stream_finishes_first_test())).0).release().cast())
    };
}

impl StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_STREAM_FINISHES_FIRST_TEST_VTABLE
        ));
        // Test an error in a section, found by the ModuleDecoder.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_STREAM_FINISHES_FIRST_TEST_VTABLE
        ));
        // Test an error in a section, found by the ModuleDecoder.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestErrorInSectionStreamFinishesFirstTestVtable {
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
        type_info: ptr::null(),
        slots: StreamingCompilationTestSingleThreadedTestErrorInSectionStreamFinishesFirstTestVtable {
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

pub unsafe fn run_stream_test_error_in_section_compiler_finishes_first(
    platform: Ptr<MockPlatform>,
    isolate: Ptr<Isolate>,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let buffer = get_module_with_invalid_section(tester.zone());
    tester.on_bytes_received(buffer.begin(), rt::ptr_diff(buffer.end(), buffer.begin()) as usize);
    tester.run_compiler_tasks();
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_rejected(), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_error_in_section_compiler_finishes_first(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_COMPILER_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_error_in_section_compiler_finishes_first_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_COMPILER_FINISHES_FIRST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestErrorInSectionCompilerFinishesFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 585), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest>::new_streaming_compilation_test_async_test_error_in_section_compiler_finishes_first_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_error_in_section_compiler_finishes_first(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_COMPILER_FINISHES_FIRST_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_error_in_section_compiler_finishes_first_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_COMPILER_FINISHES_FIRST_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestErrorInSectionCompilerFinishesFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 585), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest>::new_streaming_compilation_test_single_threaded_test_error_in_section_compiler_finishes_first_test())).0).release().cast())
    };
}

impl StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_COMPILER_FINISHES_FIRST_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_COMPILER_FINISHES_FIRST_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestErrorInSectionCompilerFinishesFirstTestVtable {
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
        type_info: ptr::null(),
        slots: StreamingCompilationTestSingleThreadedTestErrorInSectionCompilerFinishesFirstTestVtable {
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

pub unsafe fn run_stream_test_error_in_section_with_cuts(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    let buffer = get_module_with_invalid_section(tester.zone());
    let mut current = buffer.begin();
    let mut remaining = rt::ptr_diff(buffer.end(), buffer.begin()) as usize;
    while current < buffer.end() {
        let size = remaining.min(10);
        tester.on_bytes_received(current, size);
        tester.run_compiler_tasks();
        current = current.add(10);
        remaining = remaining.wrapping_sub(size);
    }
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_rejected(), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInSectionWithCutsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestErrorInSectionWithCutsTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestErrorInSectionWithCutsTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_error_in_section_with_cuts(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_WITH_CUTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_error_in_section_with_cuts_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_WITH_CUTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestErrorInSectionWithCuts".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 597)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 597), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 597), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestErrorInSectionWithCutsTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestErrorInSectionWithCutsTest>::new_streaming_compilation_test_async_test_error_in_section_with_cuts_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_error_in_section_with_cuts(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_WITH_CUTS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_error_in_section_with_cuts_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_WITH_CUTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestErrorInSectionWithCuts".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 597)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 597), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 597), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest>::new_streaming_compilation_test_single_threaded_test_error_in_section_with_cuts_test())).0).release().cast())
    };
}

impl StreamingCompilationTestAsyncTestErrorInSectionWithCutsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_WITH_CUTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_WITH_CUTS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestErrorInSectionWithCutsTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestErrorInSectionWithCutsTestVtable {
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

pub unsafe fn get_module_with_invalid_section_size(zone: Ptr<Zone>) -> ZoneBuffer {
    // We get a valid module and overwrite the size of the first section with an
    // invalid value.
    let buffer = get_valid_module_bytes(zone);
    // 9 == 4 (wasm magic) + 4 (version) + 1 (section code)
    let section_size_address = buffer.begin().add(9);
    // 0x808080800F is an invalid module size in leb encoding.
    *section_size_address.add(0).m() = 0x80;
    *section_size_address.add(1).m() = 0x80;
    *section_size_address.add(2).m() = 0x80;
    *section_size_address.add(3).m() = 0x80;
    *section_size_address.add(4).m() = 0x0F;
    buffer
}

pub unsafe fn run_stream_test_error_in_section_size_stream_finishes_first(
    platform: Ptr<MockPlatform>,
    isolate: Ptr<Isolate>,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let buffer = get_module_with_invalid_section_size(tester.zone());
    tester.on_bytes_received(buffer.begin(), rt::ptr_diff(buffer.end(), buffer.begin()) as usize);
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_rejected(), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_error_in_section_size_stream_finishes_first(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_STREAM_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_error_in_section_size_stream_finishes_first_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_STREAM_FINISHES_FIRST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestErrorInSectionSizeStreamFinishesFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 631)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 631), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 631), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest>::new_streaming_compilation_test_async_test_error_in_section_size_stream_finishes_first_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_error_in_section_size_stream_finishes_first(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_STREAM_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_error_in_section_size_stream_finishes_first_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_STREAM_FINISHES_FIRST_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestErrorInSectionSizeStreamFinishesFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 631)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 631), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 631), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest>::new_streaming_compilation_test_single_threaded_test_error_in_section_size_stream_finishes_first_test())).0).release().cast())
    };
}

impl StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_STREAM_FINISHES_FIRST_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_STREAM_FINISHES_FIRST_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestErrorInSectionSizeStreamFinishesFirstTestVtable {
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
        type_info: ptr::null(),
        slots: StreamingCompilationTestSingleThreadedTestErrorInSectionSizeStreamFinishesFirstTestVtable {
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

pub unsafe fn run_stream_test_error_in_section_size_compiler_finishes_first(
    platform: Ptr<MockPlatform>,
    isolate: Ptr<Isolate>,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let buffer = get_module_with_invalid_section_size(tester.zone());
    tester.on_bytes_received(buffer.begin(), rt::ptr_diff(buffer.end(), buffer.begin()) as usize);
    tester.run_compiler_tasks();
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_rejected(), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_error_in_section_size_compiler_finishes_first(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_COMPILER_FINISHES_FIRST_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_error_in_section_size_compiler_finishes_first_test_test_info()
{
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_COMPILER_FINISHES_FIRST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestErrorInSectionSizeCompilerFinishesFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 641)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 641), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 641), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest>::new_streaming_compilation_test_async_test_error_in_section_size_compiler_finishes_first_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_error_in_section_size_compiler_finishes_first(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_COMPILER_FINISHES_FIRST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_error_in_section_size_compiler_finishes_first_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_COMPILER_FINISHES_FIRST_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestErrorInSectionSizeCompilerFinishesFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 641)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 641), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 641), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest>::new_streaming_compilation_test_single_threaded_test_error_in_section_size_compiler_finishes_first_test())).0).release().cast())
    };
}

impl StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_COMPILER_FINISHES_FIRST_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_COMPILER_FINISHES_FIRST_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestErrorInSectionSizeCompilerFinishesFirstTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestErrorInSectionSizeCompilerFinishesFirstTestVtable {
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

pub unsafe fn run_stream_test_error_in_section_size_with_cuts(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    let buffer = get_module_with_invalid_section_size(tester.zone());
    let mut current = buffer.begin();
    let mut remaining = rt::ptr_diff(buffer.end(), buffer.begin()) as usize;
    while current < buffer.end() {
        let size = remaining.min(10);
        tester.on_bytes_received(current, size);
        tester.run_compiler_tasks();
        current = current.add(10);
        remaining = remaining.wrapping_sub(size);
    }
    tester.run_compiler_tasks();
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_rejected(), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_error_in_section_size_with_cuts(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_WITH_CUTS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_error_in_section_size_with_cuts_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_WITH_CUTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestErrorInSectionSizeWithCuts".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 652)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 652), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 652), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest>::new_streaming_compilation_test_async_test_error_in_section_size_with_cuts_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_error_in_section_size_with_cuts(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_WITH_CUTS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_error_in_section_size_with_cuts_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_WITH_CUTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestErrorInSectionSizeWithCuts".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 652)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 652), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 652), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest>::new_streaming_compilation_test_single_threaded_test_error_in_section_size_with_cuts_test())).0).release().cast())
    };
}

impl StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_SECTION_SIZE_WITH_CUTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_SECTION_SIZE_WITH_CUTS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestErrorInSectionSizeWithCutsTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestErrorInSectionSizeWithCutsTestVtable {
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

/// Test an error in the code section, found by the ModuleDecoder. The error is a
/// functions count in the code section which differs from the functions count in
/// the function section.
pub unsafe fn run_stream_test_error_in_code_section_detected_by_module_decoder(
    platform: Ptr<MockPlatform>,
    isolate: Ptr<Isolate>,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [
        /* body size */ 4 & (1u8 << 7).wrapping_sub(1),
        u32v_1_2!(),
        EXPR_LOCAL_GET as u8,
        0,
        /* body */ EXPR_END as u8,
    ];
    tester.on_bytes_received(
        RUN_STREAM_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_MODULE_DECODER_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_MODULE_DECODER_BYTES.p()),
    );
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_rejected(), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest {
    pub unsafe fn test_body(&self) {
        // Test an error in the code section, found by the ModuleDecoder. The error is a
        // functions count in the code section which differs from the functions count in
        // the function section.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_error_in_code_section_detected_by_module_decoder(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_MODULE_DECODER_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_error_in_code_section_detected_by_module_decoder_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_MODULE_DECODER_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestErrorInCodeSectionDetectedByModuleDecoder".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 674)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 674), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 674), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTest>::new_streaming_compilation_test_async_test_error_in_code_section_detected_by_module_decoder_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest {
    pub unsafe fn test_body(&self) {
        // Test an error in the code section, found by the ModuleDecoder. The error is a
        // functions count in the code section which differs from the functions count in
        // the function section.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_error_in_code_section_detected_by_module_decoder(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_MODULE_DECODER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_error_in_code_section_detected_by_module_decoder_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_MODULE_DECODER_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestErrorInCodeSectionDetectedByModuleDecoder".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 674)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 674), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 674), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest>::new_streaming_compilation_test_single_threaded_test_error_in_code_section_detected_by_module_decoder_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_MODULE_DECODER_TEST_VTABLE
        ));
        // Test an error in the code section, found by the ModuleDecoder. The error is a
        // functions count in the code section which differs from the functions count in
        // the function section.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_MODULE_DECODER_TEST_VTABLE));
        // Test an error in the code section, found by the ModuleDecoder. The error is a
        // functions count in the code section which differs from the functions count in
        // the function section.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
        type_info: ptr::null(),
        slots: StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByModuleDecoderTestVtable {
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
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByModuleDecoderTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut WithMockPlatformMixin).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

pub unsafe fn run_stream_test_section_order_error_with_empty_code_section(
    platform: Ptr<MockPlatform>,
    isolate: Ptr<Isolate>,
) {
    // Valid: Export, then Code.
    // Invalid: Code, then Export.
    rt::object!(tester_valid = StreamTester::construct(isolate));
    tester_valid.on_bytes_received(
        RUN_STREAM_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_VALID.p().cast(),
        rt::len(RUN_STREAM_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_VALID.p()),
    );
    tester_valid.finish_stream();
    tester_valid.run_compiler_tasks();
    check!(tester_valid.is_promise_fulfilled(), c"tester_valid.IsPromiseFulfilled()");
    rt::object!(tester_invalid = StreamTester::construct(isolate));
    tester_invalid.on_bytes_received(
        RUN_STREAM_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_INVALID.p().cast(),
        rt::len(RUN_STREAM_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_INVALID.p()),
    );
    tester_invalid.finish_stream();
    tester_invalid.run_compiler_tasks();
    check!(tester_invalid.is_promise_rejected(), c"tester_invalid.IsPromiseRejected()");
    let _cmp = usize::MAX != tester_invalid.error_message().find_str(c"unexpected section <Export>".p(), 0);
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

rt::derives!(StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_section_order_error_with_empty_code_section(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_section_order_error_with_empty_code_section_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestSectionOrderErrorWithEmptyCodeSection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 710)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 710), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 710), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTest>::new_streaming_compilation_test_async_test_section_order_error_with_empty_code_section_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_section_order_error_with_empty_code_section(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_section_order_error_with_empty_code_section_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestSectionOrderErrorWithEmptyCodeSection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 710)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 710), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 710), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest>::new_streaming_compilation_test_single_threaded_test_section_order_error_with_empty_code_section_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SECTION_ORDER_ERROR_WITH_EMPTY_CODE_SECTION_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestSectionOrderErrorWithEmptyCodeSectionTestVtable {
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
        type_info: ptr::null(),
        slots: StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithEmptyCodeSectionTestVtable {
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

pub unsafe fn run_stream_test_section_order_error_with_non_empty_code_section(
    platform: Ptr<MockPlatform>,
    isolate: Ptr<Isolate>,
) {
    // Valid: Export, then Code.
    // Invalid: Code, then Export.
    rt::object!(tester_valid = StreamTester::construct(isolate));
    tester_valid.on_bytes_received(
        RUN_STREAM_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_VALID.p().cast(),
        rt::len(RUN_STREAM_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_VALID.p()),
    );
    tester_valid.finish_stream();
    tester_valid.run_compiler_tasks();
    check!(tester_valid.is_promise_fulfilled(), c"tester_valid.IsPromiseFulfilled()");
    rt::object!(tester_invalid = StreamTester::construct(isolate));
    tester_invalid.on_bytes_received(
        RUN_STREAM_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_INVALID.p().cast(),
        rt::len(RUN_STREAM_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_INVALID.p()),
    );
    tester_invalid.finish_stream();
    tester_invalid.run_compiler_tasks();
    check!(tester_invalid.is_promise_rejected(), c"tester_invalid.IsPromiseRejected()");
    let _cmp = usize::MAX != tester_invalid.error_message().find_str(c"unexpected section <Export>".p(), 0);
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

rt::derives!(StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_section_order_error_with_non_empty_code_section(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_section_order_error_with_non_empty_code_section_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestSectionOrderErrorWithNonEmptyCodeSection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 733)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 733), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 733), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTest>::new_streaming_compilation_test_async_test_section_order_error_with_non_empty_code_section_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_section_order_error_with_non_empty_code_section(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_section_order_error_with_non_empty_code_section_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestSectionOrderErrorWithNonEmptyCodeSection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 733)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 733), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 733), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest>::new_streaming_compilation_test_single_threaded_test_section_order_error_with_non_empty_code_section_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SECTION_ORDER_ERROR_WITH_NON_EMPTY_CODE_SECTION_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
        type_info: ptr::null(),
        slots: StreamingCompilationTestAsyncTestSectionOrderErrorWithNonEmptyCodeSectionTestVtable {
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
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: StreamingCompilationTestSingleThreadedTestSectionOrderErrorWithNonEmptyCodeSectionTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut WithMockPlatformMixin).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

/// Test an error in the code section, found by the StreamingDecoder. The error
/// is an invalid function body size, so that there are not enough bytes in the
/// code section for the function body.
pub unsafe fn run_stream_test_error_in_code_section_detected_by_streaming_decoder(
    platform: Ptr<MockPlatform>,
    isolate: Ptr<Isolate>,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [
        /* !!! invalid body size !!! */ 26 & (1u8 << 7).wrapping_sub(1),
        u32v_1_2!(),
        EXPR_LOCAL_GET as u8,
        0,
        /* body */ EXPR_END as u8,
    ];
    tester.on_bytes_received(
        RUN_STREAM_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_STREAMING_DECODER_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_STREAMING_DECODER_BYTES.p()),
    );
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_rejected(), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest {
    pub unsafe fn test_body(&self) {
        // Test an error in the code section, found by the StreamingDecoder. The error
        // is an invalid function body size, so that there are not enough bytes in the
        // code section for the function body.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_error_in_code_section_detected_by_streaming_decoder(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_STREAMING_DECODER_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_error_in_code_section_detected_by_streaming_decoder_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_STREAMING_DECODER_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestErrorInCodeSectionDetectedByStreamingDecoder".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 765)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 765), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 765), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTest>::new_streaming_compilation_test_async_test_error_in_code_section_detected_by_streaming_decoder_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest {
    pub unsafe fn test_body(&self) {
        // Test an error in the code section, found by the StreamingDecoder. The error
        // is an invalid function body size, so that there are not enough bytes in the
        // code section for the function body.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_error_in_code_section_detected_by_streaming_decoder(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_STREAMING_DECODER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_error_in_code_section_detected_by_streaming_decoder_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_STREAMING_DECODER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoder".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 765)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 765), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 765), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest>::new_streaming_compilation_test_single_threaded_test_error_in_code_section_detected_by_streaming_decoder_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_STREAMING_DECODER_TEST_VTABLE
        ));
        // Test an error in the code section, found by the StreamingDecoder. The error
        // is an invalid function body size, so that there are not enough bytes in the
        // code section for the function body.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_STREAMING_DECODER_TEST_VTABLE));
        // Test an error in the code section, found by the StreamingDecoder. The error
        // is an invalid function body size, so that there are not enough bytes in the
        // code section for the function body.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
        type_info: ptr::null(),
        slots: StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByStreamingDecoderTestVtable {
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
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByStreamingDecoderTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut WithMockPlatformMixin).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

/// Test an error in the code section, found by the Compiler. The error is an
/// invalid return type.
pub unsafe fn run_stream_test_error_in_code_section_detected_by_compiler(
    platform: Ptr<MockPlatform>,
    isolate: Ptr<Isolate>,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [u32v_1_4!(), u32v_1_2!(), EXPR_LOCAL_GET as u8, 0, /* body */ EXPR_END as u8];
    let mut invalid_code: [u8; 5] = [u32v_1_4!(), u32v_1_2!(), EXPR_I64_CONST as u8, 0, /* body */ EXPR_END as u8];
    tester.on_bytes_received(
        RUN_STREAM_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_COMPILER_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_COMPILER_BYTES.p()),
    );
    tester.run_compiler_tasks();
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.run_compiler_tasks();
    tester.on_bytes_received(invalid_code.p().cast(), arraysize!(invalid_code));
    tester.run_compiler_tasks();
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.run_compiler_tasks();
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_rejected(), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest {
    pub unsafe fn test_body(&self) {
        // Test an error in the code section, found by the Compiler. The error is an
        // invalid return type.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_error_in_code_section_detected_by_compiler(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_COMPILER_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_error_in_code_section_detected_by_compiler_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_COMPILER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestErrorInCodeSectionDetectedByCompiler".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 804)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 804), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 804), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTest>::new_streaming_compilation_test_async_test_error_in_code_section_detected_by_compiler_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest {
    pub unsafe fn test_body(&self) {
        // Test an error in the code section, found by the Compiler. The error is an
        // invalid return type.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_error_in_code_section_detected_by_compiler(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_COMPILER_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_error_in_code_section_detected_by_compiler_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_COMPILER_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestErrorInCodeSectionDetectedByCompiler".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 804)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 804), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 804), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest>::new_streaming_compilation_test_single_threaded_test_error_in_code_section_detected_by_compiler_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_COMPILER_TEST_VTABLE
        ));
        // Test an error in the code section, found by the Compiler. The error is an
        // invalid return type.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ERROR_IN_CODE_SECTION_DETECTED_BY_COMPILER_TEST_VTABLE
        ));
        // Test an error in the code section, found by the Compiler. The error is an
        // invalid return type.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestErrorInCodeSectionDetectedByCompilerTestVtable {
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
        type_info: ptr::null(),
        slots: StreamingCompilationTestSingleThreadedTestErrorInCodeSectionDetectedByCompilerTestVtable {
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

/// Test Abort before any bytes arrive.
pub unsafe fn run_stream_test_abort_immediately(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    rt::scoped(tester.stream()).0.abort();
    tester.run_compiler_tasks();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortImmediatelyTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestAbortImmediatelyTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestAbortImmediatelyTest {
    pub unsafe fn test_body(&self) {
        // Test Abort before any bytes arrive.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_immediately(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_IMMEDIATELY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_immediately_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_IMMEDIATELY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestAbortImmediately".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 852)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 852), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 852), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestAbortImmediatelyTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAbortImmediatelyTest>::new_streaming_compilation_test_async_test_abort_immediately_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortImmediatelyTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestAbortImmediatelyTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestAbortImmediatelyTest {
    pub unsafe fn test_body(&self) {
        // Test Abort before any bytes arrive.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_immediately(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_IMMEDIATELY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_immediately_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_IMMEDIATELY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestAbortImmediately".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 852)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 852), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 852), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestAbortImmediatelyTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortImmediatelyTest>::new_streaming_compilation_test_single_threaded_test_abort_immediately_test())).0).release().cast())
    };
}

impl StreamingCompilationTestAsyncTestAbortImmediatelyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_IMMEDIATELY_TEST_VTABLE));
        // Test Abort before any bytes arrive.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortImmediatelyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_IMMEDIATELY_TEST_VTABLE));
        // Test Abort before any bytes arrive.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortImmediatelyTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortImmediatelyTestVtable {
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

/// Test Abort within a section.
pub unsafe fn run_stream_test_abort_within_section1(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    tester.on_bytes_received(
        RUN_STREAM_TEST_ABORT_WITHIN_SECTION1_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_ABORT_WITHIN_SECTION1_BYTES.p()),
    );
    tester.run_compiler_tasks();
    rt::scoped(tester.stream()).0.abort();
    tester.run_compiler_tasks();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortWithinSection1Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestAbortWithinSection1Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestAbortWithinSection1Test {
    pub unsafe fn test_body(&self) {
        // Test Abort within a section.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_within_section1(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_WITHIN_SECTION1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_within_section1_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_WITHIN_SECTION1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestAbortWithinSection1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 859)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 859), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 859), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestAbortWithinSection1Test>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAbortWithinSection1Test>::new_streaming_compilation_test_async_test_abort_within_section1_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortWithinSection1Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestAbortWithinSection1Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestAbortWithinSection1Test {
    pub unsafe fn test_body(&self) {
        // Test Abort within a section.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_within_section1(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_WITHIN_SECTION1_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_within_section1_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_WITHIN_SECTION1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestAbortWithinSection1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 859)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 859), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 859), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestAbortWithinSection1Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortWithinSection1Test>::new_streaming_compilation_test_single_threaded_test_abort_within_section1_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_WITHIN_SECTION1_TEST_VTABLE));
        // Test Abort within a section.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortWithinSection1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_WITHIN_SECTION1_TEST_VTABLE));
        // Test Abort within a section.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortWithinSection1TestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortWithinSection1TestVtable {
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

/// Test Abort within a section.
pub unsafe fn run_stream_test_abort_within_section2(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    tester.on_bytes_received(
        RUN_STREAM_TEST_ABORT_WITHIN_SECTION2_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_ABORT_WITHIN_SECTION2_BYTES.p()),
    );
    tester.run_compiler_tasks();
    rt::scoped(tester.stream()).0.abort();
    tester.run_compiler_tasks();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortWithinSection2Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestAbortWithinSection2Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestAbortWithinSection2Test {
    pub unsafe fn test_body(&self) {
        // Test Abort within a section.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_within_section2(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_WITHIN_SECTION2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_within_section2_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_WITHIN_SECTION2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestAbortWithinSection2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 875)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 875), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 875), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestAbortWithinSection2Test>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAbortWithinSection2Test>::new_streaming_compilation_test_async_test_abort_within_section2_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortWithinSection2Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestAbortWithinSection2Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestAbortWithinSection2Test {
    pub unsafe fn test_body(&self) {
        // Test Abort within a section.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_within_section2(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_WITHIN_SECTION2_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_within_section2_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_WITHIN_SECTION2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestAbortWithinSection2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 875)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 875), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 875), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestAbortWithinSection2Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortWithinSection2Test>::new_streaming_compilation_test_single_threaded_test_abort_within_section2_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_WITHIN_SECTION2_TEST_VTABLE));
        // Test Abort within a section.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortWithinSection2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_WITHIN_SECTION2_TEST_VTABLE));
        // Test Abort within a section.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortWithinSection2TestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortWithinSection2TestVtable {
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

/// Test Abort just before the code section.
pub unsafe fn run_stream_test_abort_after_section(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    tester.on_bytes_received(
        RUN_STREAM_TEST_ABORT_AFTER_SECTION_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_ABORT_AFTER_SECTION_BYTES.p()),
    );
    tester.run_compiler_tasks();
    rt::scoped(tester.stream()).0.abort();
    tester.run_compiler_tasks();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestAbortAfterSectionTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestAbortAfterSectionTest {
    pub unsafe fn test_body(&self) {
        // Test Abort just before the code section.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_after_section(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_SECTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_after_section_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_SECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestAbortAfterSection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 895)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 895), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 895), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestAbortAfterSectionTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAbortAfterSectionTest>::new_streaming_compilation_test_async_test_abort_after_section_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestAbortAfterSectionTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestAbortAfterSectionTest {
    pub unsafe fn test_body(&self) {
        // Test Abort just before the code section.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_after_section(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_SECTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_after_section_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_SECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestAbortAfterSection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 895)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 895), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 895), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterSectionTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortAfterSectionTest>::new_streaming_compilation_test_single_threaded_test_abort_after_section_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_SECTION_TEST_VTABLE));
        // Test Abort just before the code section.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterSectionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_SECTION_TEST_VTABLE));
        // Test Abort just before the code section.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortAfterSectionTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortAfterSectionTestVtable {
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

/// Test Abort after the function count in the code section. The compiler tasks
/// execute before the abort.
pub unsafe fn run_stream_test_abort_after_functions_count1(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    tester.on_bytes_received(
        RUN_STREAM_TEST_ABORT_AFTER_FUNCTIONS_COUNT1_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_ABORT_AFTER_FUNCTIONS_COUNT1_BYTES.p()),
    );
    tester.run_compiler_tasks();
    rt::scoped(tester.stream()).0.abort();
    tester.run_compiler_tasks();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test {
    pub unsafe fn test_body(&self) {
        // Test Abort after the function count in the code section. The compiler tasks
        // execute before the abort.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_after_functions_count1(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTIONS_COUNT1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_after_functions_count1_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTIONS_COUNT1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestAbortAfterFunctionsCount1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 912)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 912), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 912), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1Test>::new_streaming_compilation_test_async_test_abort_after_functions_count1_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test {
    pub unsafe fn test_body(&self) {
        // Test Abort after the function count in the code section. The compiler tasks
        // execute before the abort.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_after_functions_count1(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTIONS_COUNT1_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_after_functions_count1_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTIONS_COUNT1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestAbortAfterFunctionsCount1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 912)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 912), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 912), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test>::new_streaming_compilation_test_single_threaded_test_abort_after_functions_count1_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTIONS_COUNT1_TEST_VTABLE));
        // Test Abort after the function count in the code section. The compiler tasks
        // execute before the abort.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTIONS_COUNT1_TEST_VTABLE
        ));
        // Test Abort after the function count in the code section. The compiler tasks
        // execute before the abort.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortAfterFunctionsCount1TestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount1TestVtable {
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

/// Test Abort after the function count in the code section. The compiler tasks
/// do not execute before the abort.
pub unsafe fn run_stream_test_abort_after_functions_count2(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    tester.on_bytes_received(
        RUN_STREAM_TEST_ABORT_AFTER_FUNCTIONS_COUNT2_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_ABORT_AFTER_FUNCTIONS_COUNT2_BYTES.p()),
    );
    rt::scoped(tester.stream()).0.abort();
    tester.run_compiler_tasks();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test {
    pub unsafe fn test_body(&self) {
        // Test Abort after the function count in the code section. The compiler tasks
        // do not execute before the abort.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_after_functions_count2(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTIONS_COUNT2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_after_functions_count2_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTIONS_COUNT2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestAbortAfterFunctionsCount2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 938)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 938), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 938), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2Test>::new_streaming_compilation_test_async_test_abort_after_functions_count2_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test {
    pub unsafe fn test_body(&self) {
        // Test Abort after the function count in the code section. The compiler tasks
        // do not execute before the abort.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_after_functions_count2(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTIONS_COUNT2_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_after_functions_count2_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTIONS_COUNT2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestAbortAfterFunctionsCount2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 938)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 938), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 938), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test>::new_streaming_compilation_test_single_threaded_test_abort_after_functions_count2_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTIONS_COUNT2_TEST_VTABLE));
        // Test Abort after the function count in the code section. The compiler tasks
        // do not execute before the abort.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTIONS_COUNT2_TEST_VTABLE
        ));
        // Test Abort after the function count in the code section. The compiler tasks
        // do not execute before the abort.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortAfterFunctionsCount2TestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortAfterFunctionsCount2TestVtable {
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

/// Test Abort after some functions got compiled. The compiler tasks execute
/// before the abort.
pub unsafe fn run_stream_test_abort_after_function_got_compiled1(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [u32v_1_4!(), u32v_1_2!(), EXPR_LOCAL_GET as u8, 0, /* body */ EXPR_END as u8];
    tester.on_bytes_received(
        RUN_STREAM_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED1_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED1_BYTES.p()),
    );
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.run_compiler_tasks();
    rt::scoped(tester.stream()).0.abort();
    tester.run_compiler_tasks();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test {
    pub unsafe fn test_body(&self) {
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_after_function_got_compiled1(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED1_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_after_function_got_compiled1_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestAbortAfterFunctionGotCompiled1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 963)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 963), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 963), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1Test>::new_streaming_compilation_test_async_test_abort_after_function_got_compiled1_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test {
    pub unsafe fn test_body(&self) {
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_after_function_got_compiled1(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED1_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_after_function_got_compiled1_test_test_info()
{
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestAbortAfterFunctionGotCompiled1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 963)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 963), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 963), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test>::new_streaming_compilation_test_single_threaded_test_abort_after_function_got_compiled1_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED1_TEST_VTABLE));
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED1_TEST_VTABLE
        ));
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled1TestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled1TestVtable {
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

/// Test Abort after some functions got compiled. The compiler tasks execute
/// before the abort.
pub unsafe fn run_stream_test_abort_after_function_got_compiled2(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [u32v_1_4!(), u32v_1_2!(), EXPR_LOCAL_GET as u8, 0, /* body */ EXPR_END as u8];
    tester.on_bytes_received(
        RUN_STREAM_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED2_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED2_BYTES.p()),
    );
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    rt::scoped(tester.stream()).0.abort();
    tester.run_compiler_tasks();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test {
    pub unsafe fn test_body(&self) {
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_after_function_got_compiled2(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED2_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_after_function_got_compiled2_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestAbortAfterFunctionGotCompiled2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 997)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 997), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 997), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2Test>::new_streaming_compilation_test_async_test_abort_after_function_got_compiled2_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test {
    pub unsafe fn test_body(&self) {
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_after_function_got_compiled2(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED2_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_after_function_got_compiled2_test_test_info()
{
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestAbortAfterFunctionGotCompiled2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 997)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 997), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 997), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test>::new_streaming_compilation_test_single_threaded_test_abort_after_function_got_compiled2_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED2_TEST_VTABLE));
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_FUNCTION_GOT_COMPILED2_TEST_VTABLE
        ));
        // Test Abort after some functions got compiled. The compiler tasks execute
        // before the abort.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortAfterFunctionGotCompiled2TestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortAfterFunctionGotCompiled2TestVtable {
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

/// Test Abort after all functions got compiled.
pub unsafe fn run_stream_test_abort_after_code_section1(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [
        /* body size */ 4 & (1u8 << 7).wrapping_sub(1),
        u32v_1_2!(),
        EXPR_LOCAL_GET as u8,
        0,
        /* body */ EXPR_END as u8,
    ];
    tester.on_bytes_received(
        RUN_STREAM_TEST_ABORT_AFTER_CODE_SECTION1_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_ABORT_AFTER_CODE_SECTION1_BYTES.p()),
    );
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.run_compiler_tasks();
    rt::scoped(tester.stream()).0.abort();
    tester.run_compiler_tasks();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterCodeSection1Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestAbortAfterCodeSection1Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestAbortAfterCodeSection1Test {
    pub unsafe fn test_body(&self) {
        // Test Abort after all functions got compiled.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_after_code_section1(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_CODE_SECTION1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_after_code_section1_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_CODE_SECTION1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestAbortAfterCodeSection1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1029)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1029), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1029), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestAbortAfterCodeSection1Test>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAbortAfterCodeSection1Test>::new_streaming_compilation_test_async_test_abort_after_code_section1_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test {
    pub unsafe fn test_body(&self) {
        // Test Abort after all functions got compiled.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_after_code_section1(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_CODE_SECTION1_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_after_code_section1_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_CODE_SECTION1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestAbortAfterCodeSection1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1029)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1029), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1029), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test>::new_streaming_compilation_test_single_threaded_test_abort_after_code_section1_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_CODE_SECTION1_TEST_VTABLE));
        // Test Abort after all functions got compiled.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_CODE_SECTION1_TEST_VTABLE));
        // Test Abort after all functions got compiled.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortAfterCodeSection1TestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection1TestVtable {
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

/// Test Abort after all functions got compiled.
pub unsafe fn run_stream_test_abort_after_code_section2(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [
        /* body size */ 4 & (1u8 << 7).wrapping_sub(1),
        u32v_1_2!(),
        EXPR_LOCAL_GET as u8,
        0,
        /* body */ EXPR_END as u8,
    ];
    tester.on_bytes_received(
        RUN_STREAM_TEST_ABORT_AFTER_CODE_SECTION2_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_ABORT_AFTER_CODE_SECTION2_BYTES.p()),
    );
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    rt::scoped(tester.stream()).0.abort();
    tester.run_compiler_tasks();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterCodeSection2Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestAbortAfterCodeSection2Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestAbortAfterCodeSection2Test {
    pub unsafe fn test_body(&self) {
        // Test Abort after all functions got compiled.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_after_code_section2(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_CODE_SECTION2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_after_code_section2_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_CODE_SECTION2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestAbortAfterCodeSection2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1065)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1065), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1065), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestAbortAfterCodeSection2Test>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAbortAfterCodeSection2Test>::new_streaming_compilation_test_async_test_abort_after_code_section2_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test {
    pub unsafe fn test_body(&self) {
        // Test Abort after all functions got compiled.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_after_code_section2(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_CODE_SECTION2_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_after_code_section2_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_CODE_SECTION2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestAbortAfterCodeSection2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1065)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1065), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1065), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test>::new_streaming_compilation_test_single_threaded_test_abort_after_code_section2_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_CODE_SECTION2_TEST_VTABLE));
        // Test Abort after all functions got compiled.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_CODE_SECTION2_TEST_VTABLE));
        // Test Abort after all functions got compiled.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortAfterCodeSection2TestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortAfterCodeSection2TestVtable {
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

pub unsafe fn run_stream_test_abort_after_compilation_error1(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [u32v_1_4!(), u32v_1_2!(), EXPR_LOCAL_GET as u8, 0, /* body */ EXPR_END as u8];
    let mut invalid_code: [u8; 5] = [u32v_1_4!(), u32v_1_2!(), EXPR_I64_CONST as u8, 0, /* body */ EXPR_END as u8];
    tester.on_bytes_received(
        RUN_STREAM_TEST_ABORT_AFTER_COMPILATION_ERROR1_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_ABORT_AFTER_COMPILATION_ERROR1_BYTES.p()),
    );
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.on_bytes_received(invalid_code.p().cast(), arraysize!(invalid_code));
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.run_compiler_tasks();
    rt::scoped(tester.stream()).0.abort();
    tester.run_compiler_tasks();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterCompilationError1Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestAbortAfterCompilationError1Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestAbortAfterCompilationError1Test {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_after_compilation_error1(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_COMPILATION_ERROR1_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_after_compilation_error1_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_COMPILATION_ERROR1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestAbortAfterCompilationError1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1099)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1099), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1099), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestAbortAfterCompilationError1Test>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAbortAfterCompilationError1Test>::new_streaming_compilation_test_async_test_abort_after_compilation_error1_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_after_compilation_error1(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_COMPILATION_ERROR1_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_after_compilation_error1_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_COMPILATION_ERROR1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestAbortAfterCompilationError1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1099)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1099), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1099), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test>::new_streaming_compilation_test_single_threaded_test_abort_after_compilation_error1_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_COMPILATION_ERROR1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_COMPILATION_ERROR1_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortAfterCompilationError1TestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError1TestVtable {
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

pub unsafe fn run_stream_test_abort_after_compilation_error2(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [u32v_1_4!(), u32v_1_2!(), EXPR_LOCAL_GET as u8, 0, /* body */ EXPR_END as u8];
    let mut invalid_code: [u8; 5] = [u32v_1_4!(), u32v_1_2!(), EXPR_I64_CONST as u8, 0, /* body */ EXPR_END as u8];
    tester.on_bytes_received(
        RUN_STREAM_TEST_ABORT_AFTER_COMPILATION_ERROR2_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_ABORT_AFTER_COMPILATION_ERROR2_BYTES.p()),
    );
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.on_bytes_received(invalid_code.p().cast(), arraysize!(invalid_code));
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    rt::scoped(tester.stream()).0.abort();
    tester.run_compiler_tasks();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestAbortAfterCompilationError2Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestAbortAfterCompilationError2Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestAbortAfterCompilationError2Test {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_after_compilation_error2(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_COMPILATION_ERROR2_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_abort_after_compilation_error2_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_COMPILATION_ERROR2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestAbortAfterCompilationError2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1141)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1141), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1141), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestAbortAfterCompilationError2Test>(TestFactoryImpl::<StreamingCompilationTestAsyncTestAbortAfterCompilationError2Test>::new_streaming_compilation_test_async_test_abort_after_compilation_error2_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_abort_after_compilation_error2(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_COMPILATION_ERROR2_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_abort_after_compilation_error2_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_COMPILATION_ERROR2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestAbortAfterCompilationError2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1141)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1141), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1141), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test>::new_streaming_compilation_test_single_threaded_test_abort_after_compilation_error2_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ABORT_AFTER_COMPILATION_ERROR2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ABORT_AFTER_COMPILATION_ERROR2_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestAbortAfterCompilationError2TestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestAbortAfterCompilationError2TestVtable {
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

pub unsafe fn run_stream_test_only_module_header(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    tester.on_bytes_received(
        RUN_STREAM_TEST_ONLY_MODULE_HEADER_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_ONLY_MODULE_HEADER_BYTES.p()),
    );
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_fulfilled(), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestOnlyModuleHeaderTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestOnlyModuleHeaderTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestOnlyModuleHeaderTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_only_module_header(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_ONLY_MODULE_HEADER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_only_module_header_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_ONLY_MODULE_HEADER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestOnlyModuleHeader".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1182)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1182), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1182), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestOnlyModuleHeaderTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestOnlyModuleHeaderTest>::new_streaming_compilation_test_async_test_only_module_header_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_only_module_header(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ONLY_MODULE_HEADER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_only_module_header_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ONLY_MODULE_HEADER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestOnlyModuleHeader".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1182)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1182), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1182), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest>::new_streaming_compilation_test_single_threaded_test_only_module_header_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_ONLY_MODULE_HEADER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_ONLY_MODULE_HEADER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestOnlyModuleHeaderTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestOnlyModuleHeaderTestVtable {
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

pub unsafe fn run_stream_test_module_with_zero_functions(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    tester.on_bytes_received(
        RUN_STREAM_TEST_MODULE_WITH_ZERO_FUNCTIONS_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_MODULE_WITH_ZERO_FUNCTIONS_BYTES.p()),
    );
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_fulfilled(), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_module_with_zero_functions(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_ZERO_FUNCTIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_module_with_zero_functions_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_ZERO_FUNCTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestModuleWithZeroFunctions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1196)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1196), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1196), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTest>::new_streaming_compilation_test_async_test_module_with_zero_functions_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_module_with_zero_functions(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_ZERO_FUNCTIONS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_module_with_zero_functions_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_ZERO_FUNCTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestModuleWithZeroFunctions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1196)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1196), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1196), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest>::new_streaming_compilation_test_single_threaded_test_module_with_zero_functions_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_ZERO_FUNCTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_ZERO_FUNCTIONS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestModuleWithZeroFunctionsTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestModuleWithZeroFunctionsTestVtable {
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

pub unsafe fn run_stream_test_module_with_multiple_functions(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [
        /* body size */ 4 & (1u8 << 7).wrapping_sub(1),
        u32v_1_2!(),
        EXPR_LOCAL_GET as u8,
        0,
        /* body */ EXPR_END as u8,
    ];
    tester.on_bytes_received(
        RUN_STREAM_TEST_MODULE_WITH_MULTIPLE_FUNCTIONS_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_MODULE_WITH_MULTIPLE_FUNCTIONS_BYTES.p()),
    );
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.run_compiler_tasks();
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_fulfilled(), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_module_with_multiple_functions(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_MULTIPLE_FUNCTIONS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_module_with_multiple_functions_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_MULTIPLE_FUNCTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestModuleWithMultipleFunctions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1218)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1218), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1218), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTest>::new_streaming_compilation_test_async_test_module_with_multiple_functions_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_module_with_multiple_functions(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_MULTIPLE_FUNCTIONS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_module_with_multiple_functions_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_MULTIPLE_FUNCTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestModuleWithMultipleFunctions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1218)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1218), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1218), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest>::new_streaming_compilation_test_single_threaded_test_module_with_multiple_functions_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_MULTIPLE_FUNCTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_MULTIPLE_FUNCTIONS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestModuleWithMultipleFunctionsTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestModuleWithMultipleFunctionsTestVtable {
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

pub unsafe fn run_stream_test_module_with_data_section(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 5] = [
        /* body size */ 4 & (1u8 << 7).wrapping_sub(1),
        u32v_1_2!(),
        EXPR_LOCAL_GET as u8,
        0,
        /* body */ EXPR_END as u8,
    ];
    tester.on_bytes_received(
        RUN_STREAM_TEST_MODULE_WITH_DATA_SECTION_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_MODULE_WITH_DATA_SECTION_BYTES.p()),
    );
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.run_compiler_tasks();
    tester.on_bytes_received(DATA_SECTION.p().cast(), rt::len(DATA_SECTION.p()));
    tester.run_compiler_tasks();
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_fulfilled(), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestModuleWithDataSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestModuleWithDataSectionTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestModuleWithDataSectionTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_module_with_data_section(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_DATA_SECTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_module_with_data_section_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_DATA_SECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestModuleWithDataSection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1254)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1254), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1254), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestModuleWithDataSectionTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestModuleWithDataSectionTest>::new_streaming_compilation_test_async_test_module_with_data_section_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_module_with_data_section(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_DATA_SECTION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_module_with_data_section_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_DATA_SECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestModuleWithDataSection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1254)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1254), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1254), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest>::new_streaming_compilation_test_single_threaded_test_module_with_data_section_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_DATA_SECTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_DATA_SECTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestModuleWithDataSectionTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestModuleWithDataSectionTestVtable {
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

/// Test that all bytes arrive before doing any compilation. finish_stream is
/// called immediately.
pub unsafe fn run_stream_test_module_with_imported_function(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut buffer = ZoneBuffer::new(tester.zone(), ZoneBuffer::INITIAL_SIZE);
    let sigs = rt::room!(TestSignatures);
    rt::object!(builder = WasmModuleBuilder::construct(tester.zone()));
    builder.add_import_function_sig(
        string_view::of(c"Test"),
        TestSignatures::i_iii(),
        string_view::new(),
        false,
        ImportEncoding::Regular,
    );
    let f = builder.add_function(TestSignatures::i_iii());
    f.emit_code(initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_END as u8]));
    builder.write_to(buffer.p());
    tester.on_bytes_received(buffer.begin(), rt::ptr_diff(buffer.end(), buffer.begin()) as usize);
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_fulfilled(), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestModuleWithImportedFunctionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestModuleWithImportedFunctionTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestModuleWithImportedFunctionTest {
    pub unsafe fn test_body(&self) {
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called immediately.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_module_with_imported_function(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_IMPORTED_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_module_with_imported_function_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_IMPORTED_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestModuleWithImportedFunction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1298)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1298), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1298), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestModuleWithImportedFunctionTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestModuleWithImportedFunctionTest>::new_streaming_compilation_test_async_test_module_with_imported_function_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest {
    pub unsafe fn test_body(&self) {
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called immediately.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_module_with_imported_function(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_IMPORTED_FUNCTION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_module_with_imported_function_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_IMPORTED_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestModuleWithImportedFunction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1298)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1298), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1298), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest>::new_streaming_compilation_test_single_threaded_test_module_with_imported_function_test())).0).release().cast())
    };
}

impl StreamingCompilationTestAsyncTestModuleWithImportedFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_IMPORTED_FUNCTION_TEST_VTABLE));
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called immediately.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_IMPORTED_FUNCTION_TEST_VTABLE
        ));
        // Test that all bytes arrive before doing any compilation. finish_stream is
        // called immediately.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestModuleWithImportedFunctionTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestModuleWithImportedFunctionTestVtable {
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

pub unsafe fn run_stream_test_incremental_caching(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(scope_wasm_tier_up = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_tier_up.p(), false));
    let threshold: i32 = 10; // 10 bytes
    rt::object!(caching_threshold = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_caching_threshold.p(), threshold));
    rt::object!(
        caching_hard_threshold = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_caching_hard_threshold.p(), threshold)
    );
    rt::object!(tester = StreamTester::construct(isolate));
    let mut call_cache_counter: i32 = 0;
    rt::scoped(tester.stream()).0.set_more_functions_can_be_serialized_callback(Ptr::to(
        &mut rt::scoped::<function<*const __policy_storage, *const shared_ptr<NativeModule>>>(rt::function!({
            let call_cache_counter = call_cache_counter.p();
            move |native_module: Ptr<shared_ptr<NativeModule>>| {
                *call_cache_counter.m() = (*call_cache_counter).wrapping_add(1);
            }
        }))
        .0,
    ));
    let mut buffer = ZoneBuffer::new(tester.zone(), ZoneBuffer::INITIAL_SIZE);
    let sigs = rt::room!(TestSignatures);
    rt::object!(builder = WasmModuleBuilder::construct(tester.zone()));
    builder.add_memory(1);
    let mut function_names: [string_view; 3] = [string_view::of(c"f0"), string_view::of(c"f1"), string_view::of(c"f2")];
    for i in 0..3i32 {
        let f = builder.add_function(TestSignatures::v_v());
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
        let _cmp = store_length as usize == arraysize!(store_mem);
        rt::check!(_cmp, v8_fatal, c"kStoreLength == (sizeof(ArraySizeHelper(store_mem)))");
        // Produce a store {threshold} many times to reach the caching threshold.
        let code_length: u32 = 20 * 10 + 1;
        rt::local!(code, [u8; 201]);
        for j in 0..threshold {
            rt::memcpy_inline(
                code.cast::<u8>().offset((j as u32 * store_length) as isize).cast::<rt::c_void>(),
                store_mem.p().cast::<rt::c_void>(),
                store_length as usize,
            );
        }
        code.m()[(20u32 * 10 + 1 - 1) as usize] = EXPR_END as u8;
        f.emit_code_str(code.cast(), code_length);
        builder.add_export(*function_names.p().cast::<string_view>().offset(i as isize), f);
    }
    builder.write_to(buffer.p());
    tester.on_bytes_received(buffer.begin(), rt::ptr_diff(buffer.end(), buffer.begin()) as usize);
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_fulfilled(), c"tester.IsPromiseFulfilled()");
    Ptr::to(&mut rt::scoped(tester.native_module()).0);
    let i_isolate = isolate.cast::<isolate::Isolate>();
    let instance: Handle_2<WasmInstanceObject>;
    {
        let script = get_wasm_engine().get_or_create_script(
            i_isolate,
            Ptr::to(&mut rt::scoped(Ptr::to(&mut rt::scoped(tester.native_module()).0).as_shared_ptr_move()).0),
            *NO_SOURCE_URL.p(),
        );
        let module_object = WasmModuleObject::make(i_isolate, script, MaybeDirectHandle::new());
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(i_isolate, c"Instantiation".p()));
        // We instantiated before, so the second instantiation must also succeed:
        instance = indirect_handle_with_isolate(
            get_wasm_engine()
                .sync_instantiate(
                    i_isolate,
                    thrower.p(),
                    module_object,
                    MaybeDirectHandle::new(),
                    MaybeDirectHandle::new(),
                )
                .to_handle_checked(),
            i_isolate,
        );
        check!(!thrower.error(), c"!thrower.error()");
        rt::object!(code_scope = WasmCodeRefScope::construct());
        rt::scoped!(CppGCManagedPtr<NativeModule>, module = tester.native_module());
        check!(
            module.arrow_mut().get_code(0).is_null() || module.arrow_mut().get_code(0).is_liftoff(),
            c"module->GetCode(0) == nullptr || module->GetCode(0)->is_liftoff()"
        );
        check!(
            module.arrow_mut().get_code(1).is_null() || module.arrow_mut().get_code(1).is_liftoff(),
            c"module->GetCode(1) == nullptr || module->GetCode(1)->is_liftoff()"
        );
        check!(
            module.arrow_mut().get_code(2).is_null() || module.arrow_mut().get_code(2).is_liftoff(),
            c"module->GetCode(2) == nullptr || module->GetCode(2)->is_liftoff()"
        );
        // No TurboFan compilation happened yet, and therefore no call to the cache.
        check_eq!(0, call_cache_counter, c"0 == call_cache_counter");
        trigger_tier_up(i_isolate, instance.trusted_data(IsolateForSandbox::from_isolate(i_isolate)), 0);
    }
    tester.run_compiler_tasks();
    let serialized_size: usize;
    {
        rt::object!(code_scope = WasmCodeRefScope::construct());
        rt::scoped!(CppGCManagedPtr<NativeModule>, module = tester.native_module());
        check!(!module.arrow_mut().get_code(0).is_liftoff(), c"!module->GetCode(0)->is_liftoff()");
        check!(
            module.arrow_mut().get_code(1).is_null() || module.arrow_mut().get_code(1).is_liftoff(),
            c"module->GetCode(1) == nullptr || module->GetCode(1)->is_liftoff()"
        );
        check!(
            module.arrow_mut().get_code(2).is_null() || module.arrow_mut().get_code(2).is_liftoff(),
            c"module->GetCode(2) == nullptr || module->GetCode(2)->is_liftoff()"
        );
        check_eq!(1, call_cache_counter, c"1 == call_cache_counter");
        {
            rt::object!(
                serializer = WasmSerializer::construct((*Ptr::to(&mut rt::scoped(tester.native_module()).0)).raw())
            );
            serialized_size = serializer.get_serialized_native_module_size();
        }
        trigger_tier_up(i_isolate, instance.trusted_data(IsolateForSandbox::from_isolate(i_isolate)), 1);
    }
    tester.run_compiler_tasks();
    rt::object!(code_scope = WasmCodeRefScope::construct());
    rt::scoped!(CppGCManagedPtr<NativeModule>, module = tester.native_module());
    check!(!module.arrow_mut().get_code(0).is_liftoff(), c"!module->GetCode(0)->is_liftoff()");
    check!(!module.arrow_mut().get_code(1).is_liftoff(), c"!module->GetCode(1)->is_liftoff()");
    check!(
        module.arrow_mut().get_code(2).is_null() || module.arrow_mut().get_code(2).is_liftoff(),
        c"module->GetCode(2) == nullptr || module->GetCode(2)->is_liftoff()"
    );
    check_eq!(2, call_cache_counter, c"2 == call_cache_counter");
    rt::object!(serializer = WasmSerializer::construct((*Ptr::to(&mut rt::scoped(tester.native_module()).0)).raw()));
    check_lt!(
        serialized_size,
        serializer.get_serialized_native_module_size(),
        c"serialized_size < serializer.GetSerializedNativeModuleSize()"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestIncrementalCachingTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestIncrementalCachingTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestIncrementalCachingTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_incremental_caching(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_INCREMENTAL_CACHING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_incremental_caching_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_INCREMENTAL_CACHING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestIncrementalCaching".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1318)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1318), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1318), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestIncrementalCachingTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestIncrementalCachingTest>::new_streaming_compilation_test_async_test_incremental_caching_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestIncrementalCachingTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestIncrementalCachingTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestIncrementalCachingTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_incremental_caching(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_INCREMENTAL_CACHING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_incremental_caching_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_INCREMENTAL_CACHING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestIncrementalCaching".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1318)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1318), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1318), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestIncrementalCachingTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestIncrementalCachingTest>::new_streaming_compilation_test_single_threaded_test_incremental_caching_test())).0).release().cast())
    };
}

pub static NO_SOURCE_URL: rt::Const<string_view> =
    rt::Const::new(string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData });

impl StreamingCompilationTestAsyncTestIncrementalCachingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_INCREMENTAL_CACHING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestIncrementalCachingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_INCREMENTAL_CACHING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestIncrementalCachingTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestIncrementalCachingTestVtable {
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

pub unsafe fn run_stream_test_module_with_error_after_data_section(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    tester.on_bytes_received(
        RUN_STREAM_TEST_MODULE_WITH_ERROR_AFTER_DATA_SECTION_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_MODULE_WITH_ERROR_AFTER_DATA_SECTION_BYTES.p()),
    );
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_rejected(), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_module_with_error_after_data_section(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_ERROR_AFTER_DATA_SECTION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_module_with_error_after_data_section_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_ERROR_AFTER_DATA_SECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestModuleWithErrorAfterDataSection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1420)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1420), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1420), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTest>::new_streaming_compilation_test_async_test_module_with_error_after_data_section_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_module_with_error_after_data_section(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_ERROR_AFTER_DATA_SECTION_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_module_with_error_after_data_section_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_ERROR_AFTER_DATA_SECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestModuleWithErrorAfterDataSection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1420)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1420), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1420), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest>::new_streaming_compilation_test_single_threaded_test_module_with_error_after_data_section_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_MODULE_WITH_ERROR_AFTER_DATA_SECTION_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MODULE_WITH_ERROR_AFTER_DATA_SECTION_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestModuleWithErrorAfterDataSectionTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestModuleWithErrorAfterDataSectionTestVtable {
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

/// Test that cached bytes work.
pub unsafe fn run_stream_test_deserialization_bypasses_compilation(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    let wire_bytes = get_valid_module_bytes(tester.zone());
    let mut module_bytes = get_valid_compiled_module_bytes(isolate, tester.zone(), wire_bytes);
    tester.set_has_compiled_module_bytes();
    tester.on_bytes_received(wire_bytes.begin(), wire_bytes.size());
    tester.finish_stream_with_cached_module_bytes(vector_of(module_bytes.p()).to_vector());
    tester.run_compiler_tasks();
    check!(tester.is_promise_fulfilled(), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest {
    pub unsafe fn test_body(&self) {
        // Test that cached bytes work.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_deserialization_bypasses_compilation(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_DESERIALIZATION_BYPASSES_COMPILATION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_deserialization_bypasses_compilation_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_DESERIALIZATION_BYPASSES_COMPILATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestDeserializationBypassesCompilation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1455)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1455), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1455), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest>::new_streaming_compilation_test_async_test_deserialization_bypasses_compilation_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest {
    pub unsafe fn test_body(&self) {
        // Test that cached bytes work.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_deserialization_bypasses_compilation(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESERIALIZATION_BYPASSES_COMPILATION_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_deserialization_bypasses_compilation_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESERIALIZATION_BYPASSES_COMPILATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestDeserializationBypassesCompilation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1455)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1455), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1455), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest>::new_streaming_compilation_test_single_threaded_test_deserialization_bypasses_compilation_test())).0).release().cast())
    };
}

impl StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_DESERIALIZATION_BYPASSES_COMPILATION_TEST_VTABLE
        ));
        // Test that cached bytes work.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESERIALIZATION_BYPASSES_COMPILATION_TEST_VTABLE
        ));
        // Test that cached bytes work.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestDeserializationBypassesCompilationTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestDeserializationBypassesCompilationTestVtable {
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

/// Test that bad cached bytes don't cause compilation of wire bytes to fail.
pub unsafe fn run_stream_test_deserialization_fails(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    let wire_bytes = get_valid_module_bytes(tester.zone());
    let mut module_bytes = get_valid_compiled_module_bytes(isolate, tester.zone(), wire_bytes);
    // corrupt header
    let first_byte = *module_bytes.begin();
    module_bytes.patch_u8(0, first_byte.wrapping_add(1));
    tester.set_has_compiled_module_bytes();
    tester.on_bytes_received(wire_bytes.begin(), wire_bytes.size());
    tester.finish_stream_with_cached_module_bytes(vector_of(module_bytes.p()).to_vector());
    tester.run_compiler_tasks();
    check!(tester.is_promise_fulfilled(), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestDeserializationFailsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestDeserializationFailsTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestDeserializationFailsTest {
    pub unsafe fn test_body(&self) {
        // Test that bad cached bytes don't cause compilation of wire bytes to fail.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_deserialization_fails(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_DESERIALIZATION_FAILS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_deserialization_fails_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_DESERIALIZATION_FAILS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestDeserializationFails".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1470)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1470), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1470), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestDeserializationFailsTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestDeserializationFailsTest>::new_streaming_compilation_test_async_test_deserialization_fails_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestDeserializationFailsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestDeserializationFailsTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestDeserializationFailsTest {
    pub unsafe fn test_body(&self) {
        // Test that bad cached bytes don't cause compilation of wire bytes to fail.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_deserialization_fails(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESERIALIZATION_FAILS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_deserialization_fails_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESERIALIZATION_FAILS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestDeserializationFails".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1470)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1470), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1470), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestDeserializationFailsTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestDeserializationFailsTest>::new_streaming_compilation_test_single_threaded_test_deserialization_fails_test())).0).release().cast())
    };
}

impl StreamingCompilationTestAsyncTestDeserializationFailsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_DESERIALIZATION_FAILS_TEST_VTABLE));
        // Test that bad cached bytes don't cause compilation of wire bytes to fail.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestDeserializationFailsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESERIALIZATION_FAILS_TEST_VTABLE));
        // Test that bad cached bytes don't cause compilation of wire bytes to fail.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestDeserializationFailsTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestDeserializationFailsTestVtable {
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

/// Test that a non-empty function section with a missing code section fails.
pub unsafe fn run_stream_test_function_section_without_code_section(
    platform: Ptr<MockPlatform>,
    isolate: Ptr<Isolate>,
) {
    rt::object!(tester = StreamTester::construct(isolate));
    tester.on_bytes_received(
        RUN_STREAM_TEST_FUNCTION_SECTION_WITHOUT_CODE_SECTION_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_FUNCTION_SECTION_WITHOUT_CODE_SECTION_BYTES.p()),
    );
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_rejected(), c"tester.IsPromiseRejected()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest {
    pub unsafe fn test_body(&self) {
        // Test that a non-empty function section with a missing code section fails.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_function_section_without_code_section(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_FUNCTION_SECTION_WITHOUT_CODE_SECTION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_function_section_without_code_section_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_FUNCTION_SECTION_WITHOUT_CODE_SECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestFunctionSectionWithoutCodeSection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1488)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1488), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1488), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTest>::new_streaming_compilation_test_async_test_function_section_without_code_section_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest {
    pub unsafe fn test_body(&self) {
        // Test that a non-empty function section with a missing code section fails.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_function_section_without_code_section(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_FUNCTION_SECTION_WITHOUT_CODE_SECTION_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_function_section_without_code_section_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_FUNCTION_SECTION_WITHOUT_CODE_SECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestFunctionSectionWithoutCodeSection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1488)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1488), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1488), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest>::new_streaming_compilation_test_single_threaded_test_function_section_without_code_section_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_FUNCTION_SECTION_WITHOUT_CODE_SECTION_TEST_VTABLE
        ));
        // Test that a non-empty function section with a missing code section fails.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_FUNCTION_SECTION_WITHOUT_CODE_SECTION_TEST_VTABLE
        ));
        // Test that a non-empty function section with a missing code section fails.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestFunctionSectionWithoutCodeSectionTestVtable {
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
        type_info: ptr::null(),
        slots: StreamingCompilationTestSingleThreadedTestFunctionSectionWithoutCodeSectionTestVtable {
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

pub unsafe fn run_stream_test_more_functions_can_be_serialized_callback(
    platform: Ptr<MockPlatform>,
    isolate: Ptr<Isolate>,
) {
    // The "more functions can be serialized" callback will only be triggered with
    // dynamic tiering, so skip this test if dynamic tiering is disabled.
    if !V8_FLAGS.wasm_dynamic_tiering.to_value() {
        return;
    }
    // Reduce the caching threshold to 10 bytes so that our three small functions
    // trigger caching.
    rt::object!(caching_threshold = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_caching_threshold.p(), 10));
    rt::object!(caching_hard_threshold = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_caching_hard_threshold.p(), 10));
    rt::object!(tester = StreamTester::construct(isolate));
    let mut callback_called = false;
    {
        rt::scoped!(shared_ptr<StreamingDecoder>, t = tester.stream());
        rt::temp!(t_2, function<*const __policy_storage, *const shared_ptr<NativeModule>>);
        t.set_more_functions_can_be_serialized_callback({
            t_2.p().construct(RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure {
                callback_called: callback_called.p(),
            });
            t_2.live()
        });
    }
    let mut code: [u8; 5] = [/* body */ 4, u32v_1_2!(), EXPR_LOCAL_GET as u8, 0, EXPR_END as u8];
    tester.on_bytes_received(
        RUN_STREAM_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_BYTES.p()),
    );
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_fulfilled(), c"tester.IsPromiseFulfilled()");
    // Continue executing functions (eventually triggering tier-up) until the
    // callback is called at least once.
    let i_isolate = isolate.cast::<isolate::Isolate>();
    rt::scoped!(VectorWasmExportedFunction, exported_functions = VectorWasmExportedFunction::new());
    {
        rt::scoped!(
            ErrorThrower,
            thrower = ErrorThrower::new(i_isolate, c"TestMoreFunctionsCanBeSerializedCallback".p())
        );
        let instance = get_wasm_engine()
            .sync_instantiate(
                i_isolate,
                thrower.p(),
                tester.module_object(),
                MaybeDirectHandle::new(),
                MaybeDirectHandle::new(),
            )
            .to_handle_checked();
        check!(!thrower.error(), c"!thrower.error()");
        let mut t = rt::room!([Ptr<i8>; 3]);
        *t.p().cast::<Ptr<i8>>().m() = c"a".p();
        *t.p().cast::<Ptr<i8>>().add(1).m() = c"b".p();
        *t.p().cast::<Ptr<i8>>().add(2).m() = c"c".p();
        let range = initializer_list::<Ptr<i8>>::of(t.p().raw());
        for function_name in rt::values(range.begin(), range.end()) {
            exported_functions.push_back_move(indirect_handle_with_isolate(
                get_exported_function(i_isolate, instance, function_name).to_handle_checked(),
                i_isolate,
            ));
        }
    }
    // If Liftoff is enabled, then the callback should only be called after
    // tiering up.
    rt::check!(
        !V8_FLAGS.liftoff.to_value() || !callback_called,
        v8_fatal,
        c"v8_flags.liftoff implies !callback_called"
    );
    while !callback_called {
        let begin = exported_functions.begin_mut();
        let end = exported_functions.end_mut();
        while !eq_wrap_iter(begin, end) {
            let exported_function = <DirectHandle<WasmExportedFunction>>::from_handle(*begin.deref());
            Execution::call(
                i_isolate,
                DirectHandle::from_direct_handle_wasm_exported_function(exported_function),
                DirectHandle::from_handle_undefined(i_isolate.factory().undefined_value()),
                Vector::new(),
            )
            .check();
            begin.inc();
        }
        tester.run_compiler_tasks();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_more_functions_can_be_serialized_callback(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_more_functions_can_be_serialized_callback_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestMoreFunctionsCanBeSerializedCallback".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1513)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1513), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1513), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTest>::new_streaming_compilation_test_async_test_more_functions_can_be_serialized_callback_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_more_functions_can_be_serialized_callback(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_more_functions_can_be_serialized_callback_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestMoreFunctionsCanBeSerializedCallback".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1513)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1513), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1513), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest>::new_streaming_compilation_test_single_threaded_test_more_functions_can_be_serialized_callback_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure {
    pub callback_called: Ptr<bool>,
}

impl RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure {
    #[inline]
    pub unsafe fn call(&self, mut module: shared_ptr<NativeModule>) {
        let _module = rt::guard(module.p());
        *self.callback_called.m() = true;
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackTestVtable {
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
        type_info: ptr::null(),
        slots: StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackTestVtable {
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

pub unsafe fn run_stream_test_more_functions_can_be_serialized_callback_with_timeout(
    platform: Ptr<MockPlatform>,
    isolate: Ptr<Isolate>,
) {
    // The "more functions can be serialized" callback will only be triggered with
    // dynamic tiering, so skip this test if dynamic tiering is disabled.
    if !V8_FLAGS.wasm_dynamic_tiering.to_value() {
        return;
    }
    // Reduce the caching threshold to 10 bytes so that our three small functions
    // trigger caching.
    rt::object!(caching_threshold = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_caching_threshold.p(), 10));
    rt::object!(caching_hard_threshold = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_caching_hard_threshold.p(), 10));
    // Set the caching timeout to 10ms.
    let caching_timeout_ms: i32 = 10;
    rt::object!(
        caching_timeout = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_caching_timeout_ms.p(), caching_timeout_ms)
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
        rt::scoped!(shared_ptr<StreamingDecoder>, t = tester.stream());
        rt::temp!(t_2, function<*const __policy_storage, *const shared_ptr<NativeModule>>);
        t.set_more_functions_can_be_serialized_callback({
            t_2.p().construct(RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure {
                last_time_callback_was_called: last_time_callback_was_called.p(),
                caching_was_triggered,
            });
            t_2.live()
        });
    }
    // This is used when waiting for the semaphore to be signalled. We need to
    // continue running compiler tasks while waiting.
    let wait_for_caching = move |ms: i32| -> bool {
        let one_ms = TimeDelta { delta: 1000 };
        for _ in 0..ms {
            if caching_was_triggered.wait_for(one_ms.p()) {
                return true;
            }
            tester.run_compiler_tasks();
        }
        false
    };
    let mut code: [u8; 5] = [/* body */ 4, u32v_1_2!(), EXPR_LOCAL_GET as u8, 0, EXPR_END as u8];
    tester.on_bytes_received(
        RUN_STREAM_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_WITH_TIMEOUT_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_WITH_TIMEOUT_BYTES.p()),
    );
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_fulfilled(), c"tester.IsPromiseFulfilled()");
    let i_isolate = isolate.cast::<isolate::Isolate>();
    let instance: Handle_2<WasmInstanceObject>;
    {
        // Create an instance.
        rt::scoped!(
            ErrorThrower,
            thrower = ErrorThrower::new(i_isolate, c"TestMoreFunctionsCanBeSerializedCallback".p())
        );
        instance = indirect_handle_with_isolate(
            get_wasm_engine()
                .sync_instantiate(
                    i_isolate,
                    thrower.p(),
                    tester.module_object(),
                    MaybeDirectHandle::new(),
                    MaybeDirectHandle::new(),
                )
                .to_handle_checked(),
            i_isolate,
        );
        check!(!thrower.error(), c"!thrower.error()");
        // Execute the first function 100 times (which triggers tier-up and hence
        // caching).
        let func_a =
            get_exported_function(i_isolate, DirectHandle::from_handle(instance), c"a".p()).to_handle_checked();
        let receiver =
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(i_isolate.factory().undefined_value());
        for _ in 0..100i32 {
            Execution::call(
                i_isolate,
                DirectHandle::from_direct_handle_wasm_exported_function(func_a),
                receiver,
                Vector::new(),
            )
            .check();
        }
    }
    // Ensure that background compilation is being executed.
    tester.run_compiler_tasks();
    // The caching callback should be called within the next second (be generous).
    check!(wait_for_caching(caching_expected_timeout_ms), c"WaitForCaching(caching_expected_timeout_ms)");
    // There should be no other caching happening within the next 20ms.
    check!(!wait_for_caching(no_caching_expected_timeout_ms), c"!WaitForCaching(no_caching_expected_timeout_ms)");
    {
        // Now execute the other two functions 100 times and validate that this
        // triggers another event (but not two).
        let mut func_b_and_c: [DirectHandle<WasmExportedFunction>; 2] = [
            get_exported_function(i_isolate, DirectHandle::from_handle(instance), c"b".p()).to_handle_checked(),
            get_exported_function(i_isolate, DirectHandle::from_handle(instance), c"c".p()).to_handle_checked(),
        ];
        let receiver =
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(i_isolate.factory().undefined_value());
        for _ in 0..100i32 {
            for func in rt::values_in(func_b_and_c.p()) {
                Execution::call(
                    i_isolate,
                    DirectHandle::from_direct_handle_wasm_exported_function(func),
                    receiver,
                    Vector::new(),
                )
                .check();
            }
        }
    }
    // Ensure that background compilation is being executed.
    tester.run_compiler_tasks();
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

rt::derives!(StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_more_functions_can_be_serialized_callback_with_timeout(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_WITH_TIMEOUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_more_functions_can_be_serialized_callback_with_timeout_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_WITH_TIMEOUT_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeout".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1594)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1594), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1594), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest>::new_streaming_compilation_test_async_test_more_functions_can_be_serialized_callback_with_timeout_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_more_functions_can_be_serialized_callback_with_timeout(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_WITH_TIMEOUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_more_functions_can_be_serialized_callback_with_timeout_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_WITH_TIMEOUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeout".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1594)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1594), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1594), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest>::new_streaming_compilation_test_single_threaded_test_more_functions_can_be_serialized_callback_with_timeout_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure {
    pub last_time_callback_was_called: Ptr<TimeTicks>,
    pub caching_was_triggered: Ptr<Semaphore>,
}

impl RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure {
    #[inline]
    pub unsafe fn call(&self, mut module: shared_ptr<NativeModule>) {
        let _module = rt::guard(module.p());
        let now = TimeTicks::now();
        let ms_since_last_time = now.sub(*self.last_time_callback_was_called).in_milliseconds();
        // The timeout should have been respected.
        let _cmp = 10 <= ms_since_last_time;
        rt::check!(_cmp, v8_fatal, c"kCachingTimeoutMs <= ms_since_last_time");
        *self.last_time_callback_was_called.m() = now;
        self.caching_was_triggered.signal();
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_WITH_TIMEOUT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_WITH_TIMEOUT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
        type_info: ptr::null(),
        slots: StreamingCompilationTestAsyncTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTestVtable {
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
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: StreamingCompilationTestSingleThreadedTestMoreFunctionsCanBeSerializedCallbackWithTimeoutTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut WithMockPlatformMixin).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

pub unsafe fn run_stream_test_hard_caching_threshold(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    // The "more functions can be serialized" callback will only be triggered with
    // dynamic tiering, so skip this test if dynamic tiering is disabled.
    if !V8_FLAGS.wasm_dynamic_tiering.to_value() {
        return;
    }
    // Reduce the caching threshold to 1 byte and set the hard threshold to 10
    // bytes so that one small function hits both thresholds.
    rt::object!(caching_threshold = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_caching_threshold.p(), 1));
    rt::object!(caching_hard_threshold = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_caching_hard_threshold.p(), 10));
    // Set a caching timeout such that the hard threshold has any meaning. This
    // timeout should never be reached.
    let caching_timeout_ms: i32 = 1000;
    rt::object!(
        caching_timeout = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_caching_timeout_ms.p(), caching_timeout_ms)
    );
    // Use a semaphore to wait for the caching event on the main thread.
    let mut caching_was_triggered = AtomicBool::from_value(false);
    rt::object!(tester = StreamTester::construct(isolate));
    rt::scoped(tester.stream()).0.set_more_functions_can_be_serialized_callback(Ptr::to(
        &mut rt::scoped::<function<*const __policy_storage, *const shared_ptr<NativeModule>>>(rt::function!({
            let caching_was_triggered = caching_was_triggered.p();
            move |module: Ptr<shared_ptr<NativeModule>>| {
                caching_was_triggered.assign(true);
            }
        }))
        .0,
    ));
    tester.on_bytes_received(
        RUN_STREAM_TEST_HARD_CACHING_THRESHOLD_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_HARD_CACHING_THRESHOLD_BYTES.p()),
    );
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_fulfilled(), c"tester.IsPromiseFulfilled()");
    check!(
        !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&caching_was_triggered),
        c"!caching_was_triggered"
    );
    {
        // Create an instance.
        let i_isolate = isolate.cast::<isolate::Isolate>();
        rt::scoped!(
            ErrorThrower,
            thrower = ErrorThrower::new(i_isolate, c"TestMoreFunctionsCanBeSerializedCallback".p())
        );
        let instance = get_wasm_engine()
            .sync_instantiate(
                i_isolate,
                thrower.p(),
                tester.module_object(),
                MaybeDirectHandle::new(),
                MaybeDirectHandle::new(),
            )
            .to_handle_checked();
        check!(!thrower.error(), c"!thrower.error()");
        check!(
            !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&caching_was_triggered),
            c"!caching_was_triggered"
        );
        // Execute the function 100 times (which triggers tier-up and hence
        // caching).
        let func_a = get_exported_function(i_isolate, instance, c"a".p()).to_handle_checked();
        let receiver =
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(i_isolate.factory().undefined_value());
        for _ in 0..100i32 {
            Execution::call(
                i_isolate,
                DirectHandle::from_direct_handle_wasm_exported_function(func_a),
                receiver,
                Vector::new(),
            )
            .check();
        }
    }
    // Ensure that background compilation is being executed.
    tester.run_compiler_tasks();
    // Caching should have been triggered now.
    rt::check!(
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&caching_was_triggered),
        v8_fatal,
        c"caching_was_triggered"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestHardCachingThresholdTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestHardCachingThresholdTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestHardCachingThresholdTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_hard_caching_threshold(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_HARD_CACHING_THRESHOLD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_hard_caching_threshold_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_HARD_CACHING_THRESHOLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestHardCachingThreshold".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1734)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1734), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1734), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestHardCachingThresholdTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestHardCachingThresholdTest>::new_streaming_compilation_test_async_test_hard_caching_threshold_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestHardCachingThresholdTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestHardCachingThresholdTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestHardCachingThresholdTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_hard_caching_threshold(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_HARD_CACHING_THRESHOLD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_hard_caching_threshold_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_HARD_CACHING_THRESHOLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestHardCachingThreshold".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1734)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1734), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1734), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestHardCachingThresholdTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestHardCachingThresholdTest>::new_streaming_compilation_test_single_threaded_test_hard_caching_threshold_test())).0).release().cast())
    };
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_HARD_CACHING_THRESHOLD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestHardCachingThresholdTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_HARD_CACHING_THRESHOLD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestHardCachingThresholdTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestHardCachingThresholdTestVtable {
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

/// Regression test: if the hard caching threshold is reached while a delayed
/// {TriggerCodeCachingAfterTimeoutTask} is pending, the task finds
/// {bytes_since_last_chunk} below the threshold and returns early. It must
/// still reset {last_top_tier_compilation_timestamp}, otherwise no further
/// timeout task is ever posted for subsequent tier-up batches.
pub unsafe fn run_stream_regress_caching_timeout_stuck_after_hard_threshold(
    platform: Ptr<MockPlatform>,
    isolate: Ptr<Isolate>,
) {
    // The "more functions can be serialized" callback will only be triggered with
    // dynamic tiering, so skip this test if dynamic tiering is disabled.
    if !V8_FLAGS.wasm_dynamic_tiering.to_value() {
        return;
    }
    // With {single_threaded}, caching is always triggered immediately and no
    // timeout task is involved.
    if V8_FLAGS.single_threaded.to_value() {
        return;
    }
    // The soft threshold is tiny, so that tiering up a single function reaches
    // it. The hard threshold is initially huge and lowered after Step 1 once we
    // know the compiled size of a single function.
    rt::object!(caching_threshold = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_caching_threshold.p(), 1));
    let caching_timeout_ms: i32 = 50;
    rt::object!(
        caching_timeout = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_caching_timeout_ms.p(), caching_timeout_ms)
    );
    rt::object!(
        caching_hard_threshold = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_caching_hard_threshold.p(), 1_000_000)
    );
    rt::object!(caching_was_triggered = Semaphore::construct(0));
    rt::object!(tester = StreamTester::construct(isolate));
    rt::scoped(tester.stream()).0.set_more_functions_can_be_serialized_callback(Ptr::to(
        &mut rt::scoped::<function<*const __policy_storage, *const shared_ptr<NativeModule>>>(rt::function!(
            move |module: Ptr<shared_ptr<NativeModule>>| {
                caching_was_triggered.signal();
            }
        ))
        .0,
    ));
    // Wait for up to {ms} milliseconds for a caching event, running compiler
    // tasks in between.
    let wait_for_caching = move |ms: i32| -> bool {
        let one_ms = TimeDelta { delta: 1000 };
        for _ in 0..ms {
            if caching_was_triggered.wait_for(one_ms.p()) {
                return true;
            }
            tester.run_compiler_tasks();
        }
        false
    };
    let mut code: [u8; 5] = [/* body */ 4, u32v_1_2!(), EXPR_LOCAL_GET as u8, 0, EXPR_END as u8];
    tester.on_bytes_received(
        RUN_STREAM_REGRESS_CACHING_TIMEOUT_STUCK_AFTER_HARD_THRESHOLD_BYTES.p().cast(),
        rt::len(RUN_STREAM_REGRESS_CACHING_TIMEOUT_STUCK_AFTER_HARD_THRESHOLD_BYTES.p()),
    );
    for _ in 0..4i32 {
        tester.on_bytes_received(code.p().cast(), arraysize!(code));
    }
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_fulfilled(), c"tester.IsPromiseFulfilled()");
    let i_isolate = isolate.cast::<isolate::Isolate>();
    let instance: Handle_2<WasmInstanceObject>;
    {
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(i_isolate, c"RegressCachingTimeoutStuckAfterHard".p()));
        instance = indirect_handle_with_isolate(
            get_wasm_engine()
                .sync_instantiate(
                    i_isolate,
                    thrower.p(),
                    tester.module_object(),
                    MaybeDirectHandle::new(),
                    MaybeDirectHandle::new(),
                )
                .to_handle_checked(),
            i_isolate,
        );
        check!(!thrower.error(), c"!thrower.error()");
    }
    // Step 1: Tier up one function. This passes the soft threshold (but not the
    // hard threshold), hence schedules a delayed caching task and sets
    // {last_top_tier_compilation_timestamp}.
    trigger_tier_up(i_isolate, instance.trusted_data(IsolateForSandbox::from_isolate(i_isolate)), 0);
    tester.run_compiler_tasks();
    let one_func_size: usize;
    {
        rt::object!(code_scope = WasmCodeRefScope::construct());
        rt::scoped!(CppGCManagedPtr<NativeModule>, module = tester.native_module());
        check!(
            !module.arrow_mut().get_code(0).is_null() && !module.arrow_mut().get_code(0).is_liftoff(),
            c"module->GetCode(0) != nullptr && !module->GetCode(0)->is_liftoff()"
        );
        one_func_size = module.arrow_mut().get_code(0).instructions().size();
        check_lt_2!(0, one_func_size, c"0 < one_func_size");
    }
    // Set the hard threshold to 2x a single function's code size, so that a
    // single function stays below it while two or more functions reach it.
    V8_FLAGS.wasm_caching_hard_threshold.set(2usize.wrapping_mul(one_func_size) as i32);
    // Step 2: Before the timeout expires, tier up more functions such that the
    // hard threshold is reached. This triggers caching immediately and resets
    // {bytes_since_last_chunk}, while the delayed task from Step 1 is still
    // pending.
    trigger_tier_up(i_isolate, instance.trusted_data(IsolateForSandbox::from_isolate(i_isolate)), 1);
    trigger_tier_up(i_isolate, instance.trusted_data(IsolateForSandbox::from_isolate(i_isolate)), 2);
    tester.run_compiler_tasks();
    {
        rt::object!(code_scope = WasmCodeRefScope::construct());
        rt::scoped!(CppGCManagedPtr<NativeModule>, module = tester.native_module());
        let mut total: usize = 0;
        for i in 0..3i32 {
            check!(
                !module.arrow_mut().get_code(i as u32).is_null() && !module.arrow_mut().get_code(i as u32).is_liftoff(),
                c"module->GetCode(i) != nullptr && !module->GetCode(i)->is_liftoff()"
            );
            total = total.wrapping_add(module.arrow_mut().get_code(i as u32).instructions().size());
        }
        check_le!(
            V8_FLAGS.wasm_caching_hard_threshold.to_value() as usize,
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
    trigger_tier_up(i_isolate, instance.trusted_data(IsolateForSandbox::from_isolate(i_isolate)), 3);
    tester.run_compiler_tasks();
    check_with_msg!(wait_for_caching(10_000), c"no caching event after the timeout task returned early");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest {
    pub unsafe fn test_body(&self) {
        // Regression test: if the hard caching threshold is reached while a delayed
        // {TriggerCodeCachingAfterTimeoutTask} is pending, the task finds
        // {bytes_since_last_chunk} below the threshold and returns early. It must
        // still reset {last_top_tier_compilation_timestamp}, otherwise no further
        // timeout task is ever posted for subsequent tier-up batches.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_regress_caching_timeout_stuck_after_hard_threshold(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_REGRESS_CACHING_TIMEOUT_STUCK_AFTER_HARD_THRESHOLD_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_regress_caching_timeout_stuck_after_hard_threshold_test_test_info()
{
    *STREAMING_COMPILATION_TEST_ASYNC_REGRESS_CACHING_TIMEOUT_STUCK_AFTER_HARD_THRESHOLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncRegressCachingTimeoutStuckAfterHardThreshold".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1813)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1813), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1813), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest>(TestFactoryImpl::<StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTest>::new_streaming_compilation_test_async_regress_caching_timeout_stuck_after_hard_threshold_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest {
    pub unsafe fn test_body(&self) {
        // Regression test: if the hard caching threshold is reached while a delayed
        // {TriggerCodeCachingAfterTimeoutTask} is pending, the task finds
        // {bytes_since_last_chunk} below the threshold and returns early. It must
        // still reset {last_top_tier_compilation_timestamp}, otherwise no further
        // timeout task is ever posted for subsequent tier-up batches.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_regress_caching_timeout_stuck_after_hard_threshold(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_REGRESS_CACHING_TIMEOUT_STUCK_AFTER_HARD_THRESHOLD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_regress_caching_timeout_stuck_after_hard_threshold_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_REGRESS_CACHING_TIMEOUT_STUCK_AFTER_HARD_THRESHOLD_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedRegressCachingTimeoutStuckAfterHardThreshold".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1813)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1813), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1813), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest>::new_streaming_compilation_test_single_threaded_regress_caching_timeout_stuck_after_hard_threshold_test())).0).release().cast())
    };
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_REGRESS_CACHING_TIMEOUT_STUCK_AFTER_HARD_THRESHOLD_TEST_VTABLE
        ));
        // Regression test: if the hard caching threshold is reached while a delayed
        // {TriggerCodeCachingAfterTimeoutTask} is pending, the task finds
        // {bytes_since_last_chunk} below the threshold and returns early. It must
        // still reset {last_top_tier_compilation_timestamp}, otherwise no further
        // timeout task is ever posted for subsequent tier-up batches.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_REGRESS_CACHING_TIMEOUT_STUCK_AFTER_HARD_THRESHOLD_TEST_VTABLE
        ));
        // Regression test: if the hard caching threshold is reached while a delayed
        // {TriggerCodeCachingAfterTimeoutTask} is pending, the task finds
        // {bytes_since_last_chunk} below the threshold and returns early. It must
        // still reset {last_top_tier_compilation_timestamp}, otherwise no further
        // timeout task is ever posted for subsequent tier-up batches.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncRegressCachingTimeoutStuckAfterHardThresholdTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedRegressCachingTimeoutStuckAfterHardThresholdTestVtable {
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

/// Test that a compile error contains the name of the function, even if the name
/// section is not present at the time the error is detected.
pub unsafe fn run_stream_test_compile_error_function_name(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    let mut t = rt::room!([bool; 2]);
    *t.p().cast::<bool>().m() = false;
    *t.p().cast::<bool>().add(1).m() = true;
    let range = initializer_list::<bool>::of(t.p().raw());
    for late_names in rt::values(range.begin(), range.end()) {
        rt::object!(tester = StreamTester::construct(isolate));
        tester.on_bytes_received(BYTES_MODULE_WITH_CODE.p().cast(), rt::len(BYTES_MODULE_WITH_CODE.p()));
        if late_names {
            tester.run_compiler_tasks();
        }
        tester.on_bytes_received(BYTES_NAMES.p().cast(), rt::len(BYTES_NAMES.p()));
        tester.finish_stream();
        tester.run_compiler_tasks();
        check!(tester.is_promise_rejected(), c"tester.IsPromiseRejected()");
        let _cmp = cmp_eq_impl_str(c"CompileError: WebAssembly.compileStreaming(): Compiling function #0:\"f\" failed: function body must end with \"end\" opcode @+26".p(), tester.error_message());
        rt::check!(_cmp, v8_fatal, c"\"CompileError: WebAssembly.compileStreaming(): Compiling function \" \"#0:\\\"f\\\" failed: function body must end with \\\"end\\\" opcode @+26\" == tester.error_message()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestCompileErrorFunctionNameTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestCompileErrorFunctionNameTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestCompileErrorFunctionNameTest {
    pub unsafe fn test_body(&self) {
        // Test that a compile error contains the name of the function, even if the name
        // section is not present at the time the error is detected.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_compile_error_function_name(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_COMPILE_ERROR_FUNCTION_NAME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_compile_error_function_name_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_COMPILE_ERROR_FUNCTION_NAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestCompileErrorFunctionName".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1953)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1953), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1953), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestCompileErrorFunctionNameTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestCompileErrorFunctionNameTest>::new_streaming_compilation_test_async_test_compile_error_function_name_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest {
    pub unsafe fn test_body(&self) {
        // Test that a compile error contains the name of the function, even if the name
        // section is not present at the time the error is detected.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_compile_error_function_name(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_COMPILE_ERROR_FUNCTION_NAME_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_compile_error_function_name_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_COMPILE_ERROR_FUNCTION_NAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestCompileErrorFunctionName".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1953)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1953), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 1953), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest>::new_streaming_compilation_test_single_threaded_test_compile_error_function_name_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_COMPILE_ERROR_FUNCTION_NAME_TEST_VTABLE));
        // Test that a compile error contains the name of the function, even if the name
        // section is not present at the time the error is detected.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_COMPILE_ERROR_FUNCTION_NAME_TEST_VTABLE
        ));
        // Test that a compile error contains the name of the function, even if the name
        // section is not present at the time the error is detected.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestCompileErrorFunctionNameTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestCompileErrorFunctionNameTestVtable {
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

pub unsafe fn run_stream_test_set_module_code_section(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    let mut code: [u8; 6] = [
        /* functions count */ 1 & (1u8 << 7).wrapping_sub(1),
        /* body size */ 4 & (1u8 << 7).wrapping_sub(1),
        u32v_1_2!(),
        EXPR_LOCAL_GET as u8,
        0,
        /* body */ EXPR_END as u8,
    ];
    tester.on_bytes_received(
        RUN_STREAM_TEST_SET_MODULE_CODE_SECTION_BYTES.p().cast(),
        rt::len(RUN_STREAM_TEST_SET_MODULE_CODE_SECTION_BYTES.p()),
    );
    tester.on_bytes_received(code.p().cast(), arraysize!(code));
    tester.finish_stream();
    tester.run_compiler_tasks();
    let _cmp = Ptr::to(&mut rt::scoped(tester.native_module()).0).arrow_mut().module().code.offset() as usize
        == rt::len(RUN_STREAM_TEST_SET_MODULE_CODE_SECTION_BYTES.p());
    rt::check!(_cmp, v8_fatal, c"tester.native_module()->module()->code.offset() == (sizeof(ArraySizeHelper(bytes)))");
    let _cmp = Ptr::to(&mut rt::scoped(tester.native_module()).0).arrow_mut().module().code.length() as usize
        == arraysize!(code);
    rt::check!(_cmp, v8_fatal, c"tester.native_module()->module()->code.length() == (sizeof(ArraySizeHelper(code)))");
    check!(tester.is_promise_fulfilled(), c"tester.IsPromiseFulfilled()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestSetModuleCodeSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestSetModuleCodeSectionTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestSetModuleCodeSectionTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_set_module_code_section(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_SET_MODULE_CODE_SECTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_set_module_code_section_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_SET_MODULE_CODE_SECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestSetModuleCodeSection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2007)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2007), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2007), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestSetModuleCodeSectionTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestSetModuleCodeSectionTest>::new_streaming_compilation_test_async_test_set_module_code_section_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_set_module_code_section(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SET_MODULE_CODE_SECTION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_set_module_code_section_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SET_MODULE_CODE_SECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestSetModuleCodeSection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2007)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2007), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2007), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest>::new_streaming_compilation_test_single_threaded_test_set_module_code_section_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_SET_MODULE_CODE_SECTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_SET_MODULE_CODE_SECTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestSetModuleCodeSectionTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestSetModuleCodeSectionTestVtable {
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

/// Test that profiler does not crash when module is only partly compiled.
pub unsafe fn run_stream_test_profiling_mid_streaming(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    let i_isolate = isolate.cast::<isolate::Isolate>();
    let zone = tester.zone();
    // Build module with one exported (named) function.
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    {
        let sigs = rt::room!(TestSignatures);
        rt::object!(builder = WasmModuleBuilder::construct(zone));
        let f = builder.add_function(TestSignatures::v_v());
        f.emit_code(initializer_list::of(&[EXPR_END as u8]));
        builder.add_export(string_view::of(c"foo"), f);
        builder.write_to(buffer.p());
    }
    // Start profiler to force code logging.
    let cpu_profiler =
        CpuProfiler::make(isolate, CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    {
        let a = String::empty(isolate);
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        cpu_profiler.start_profiling_cpu_profiling_options(a, t, unique_ptr::from_ptrrtcvoid(Ptr::null()));
    }
    // Send incomplete wire bytes and start compilation.
    tester.on_bytes_received(buffer.begin(), rt::ptr_diff(buffer.end(), buffer.begin()) as usize);
    tester.run_compiler_tasks();
    // Trigger code logging explicitly like the profiler would do.
    check!(WasmCode::should_be_logged(i_isolate), c"WasmCode::ShouldBeLogged(i_isolate)");
    get_wasm_engine().log_outstanding_codes_for_isolate(i_isolate);
    check!(tester.is_promise_pending(), c"tester.IsPromisePending()");
    // Finalize stream, stop profiler and clean up.
    tester.finish_stream();
    tester.run_compiler_tasks();
    check!(tester.is_promise_fulfilled(), c"tester.IsPromiseFulfilled()");
    let profile = cpu_profiler.stop_profiling(String::empty(isolate));
    profile.delete();
    cpu_profiler.dispose();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestProfilingMidStreamingTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestProfilingMidStreamingTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestProfilingMidStreamingTest {
    pub unsafe fn test_body(&self) {
        // Test that profiler does not crash when module is only partly compiled.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_profiling_mid_streaming(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_PROFILING_MID_STREAMING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_profiling_mid_streaming_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_PROFILING_MID_STREAMING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestProfilingMidStreaming".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2041)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2041), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2041), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestProfilingMidStreamingTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestProfilingMidStreamingTest>::new_streaming_compilation_test_async_test_profiling_mid_streaming_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest {
    pub unsafe fn test_body(&self) {
        // Test that profiler does not crash when module is only partly compiled.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_profiling_mid_streaming(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_PROFILING_MID_STREAMING_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_profiling_mid_streaming_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_PROFILING_MID_STREAMING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestProfilingMidStreaming".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2041)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2041), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2041), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest>::new_streaming_compilation_test_single_threaded_test_profiling_mid_streaming_test())).0).release().cast())
    };
}

impl StreamingCompilationTestAsyncTestProfilingMidStreamingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TEST_PROFILING_MID_STREAMING_TEST_VTABLE));
        // Test that profiler does not crash when module is only partly compiled.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_PROFILING_MID_STREAMING_TEST_VTABLE));
        // Test that profiler does not crash when module is only partly compiled.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestProfilingMidStreamingTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTestProfilingMidStreamingTestVtable {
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

pub unsafe fn run_stream_tier_down_with_error(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    // https://crbug.com/1160031
    rt::object!(tester = StreamTester::construct(isolate));
    let i_isolate = isolate.cast::<isolate::Isolate>();
    let zone = tester.zone();
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    {
        let sigs = rt::room!(TestSignatures);
        rt::object!(builder = WasmModuleBuilder::construct(zone));
        // Type error at i32.add.
        builder.add_function(TestSignatures::v_v()).emit(EXPR_I32_ADD);
        builder.write_to(buffer.p());
    }
    get_wasm_engine().enter_debugging_for_isolate(i_isolate);
    tester.on_bytes_received(buffer.begin(), buffer.size());
    tester.finish_stream();
    tester.run_compiler_tasks();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTierDownWithErrorTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTierDownWithErrorTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTierDownWithErrorTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_tier_down_with_error(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TIER_DOWN_WITH_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_tier_down_with_error_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TIER_DOWN_WITH_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTierDownWithError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2081)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2081), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2081), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTierDownWithErrorTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTierDownWithErrorTest>::new_streaming_compilation_test_async_tier_down_with_error_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTierDownWithErrorTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTierDownWithErrorTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTierDownWithErrorTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_tier_down_with_error(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TIER_DOWN_WITH_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_tier_down_with_error_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TIER_DOWN_WITH_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTierDownWithError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2081)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2081), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2081), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTierDownWithErrorTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTierDownWithErrorTest>::new_streaming_compilation_test_single_threaded_tier_down_with_error_test())).0).release().cast())
    };
}

impl StreamingCompilationTestAsyncTierDownWithErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_TIER_DOWN_WITH_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTierDownWithErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_TIER_DOWN_WITH_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTierDownWithErrorTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedTierDownWithErrorTestVtable {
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

pub unsafe fn run_stream_regress1334651(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::object!(tester = StreamTester::construct(isolate));
    tester.on_bytes_received(RUN_STREAM_REGRESS1334651_BYTES.p().cast(), rt::len(RUN_STREAM_REGRESS1334651_BYTES.p()));
    tester.finish_stream();
    tester.run_compiler_tasks();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncRegress1334651Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncRegress1334651Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncRegress1334651Test {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_regress1334651(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_REGRESS1334651_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_regress1334651_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_REGRESS1334651_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncRegress1334651".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2103)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2103), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2103), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncRegress1334651Test>(TestFactoryImpl::<StreamingCompilationTestAsyncRegress1334651Test>::new_streaming_compilation_test_async_regress1334651_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedRegress1334651Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedRegress1334651Test, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedRegress1334651Test {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_regress1334651(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_REGRESS1334651_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_regress1334651_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_REGRESS1334651_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedRegress1334651".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2103)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2103), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2103), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedRegress1334651Test>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedRegress1334651Test>::new_streaming_compilation_test_single_threaded_regress1334651_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_REGRESS1334651_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedRegress1334651Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_SINGLE_THREADED_REGRESS1334651_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncRegress1334651TestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedRegress1334651TestVtable {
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

pub unsafe fn run_stream_streaming_error_crash_key_reused(platform: Ptr<MockPlatform>, isolate: Ptr<Isolate>) {
    rt::scoped!(
        RunStreamStreamingErrorCrashKeyReusedState,
        local_state = RunStreamStreamingErrorCrashKeyReusedState::new()
    );
    *RUN_STREAM_STREAMING_ERROR_CRASH_KEY_REUSED_STATE.p().m() = local_state.p();
    v8_initialization::V8::set_crash_key_callbacks(
        RunStreamStreamingErrorCrashKeyReusedClosure { _empty: 0 }.to_fn(),
        Some(move |key: *mut rt::c_void, value: string_view| {
            let key = Ptr::new(key);
            let _cmp = DUMMY_KEY.p().cast() == key;
            rt::check!(_cmp, v8_fatal, c"&dummy_key == key");
            let p = (*RUN_STREAM_STREAMING_ERROR_CRASH_KEY_REUSED_STATE.p()).set_count.p();
            *p.m() = (*p).wrapping_add(1);
            rt::scoped!(string, t = string::with_string_view(value, rt::zeroed!(allocator<i8>)));
            (*RUN_STREAM_STREAMING_ERROR_CRASH_KEY_REUSED_STATE.p()).last_value.assign_move(t.p());
        }),
    );
    {
        rt::object!(tester = StreamTester::construct(isolate));
        tester.on_bytes_received(TRUNCATED_HEADER.p().cast(), rt::len(TRUNCATED_HEADER.p()));
        tester.finish_stream();
        tester.run_compiler_tasks();
        check!(tester.is_promise_rejected(), c"tester.IsPromiseRejected()");
        check_eq!(1, local_state.alloc_count, c"1 == local_state.alloc_count");
        check_eq!(1, local_state.set_count, c"1 == local_state.set_count");
        let _cmp = cmp_eq_impl_str(c"StreamingDecoder failed".p(), local_state.last_value.p());
        rt::check!(_cmp, v8_fatal, c"\"StreamingDecoder failed\" == local_state.last_value");
    }
    {
        rt::object!(tester = StreamTester::construct(isolate));
        tester.on_bytes_received(INVALID_HEADER.p().cast(), rt::len(INVALID_HEADER.p()));
        tester.finish_stream();
        tester.run_compiler_tasks();
        check!(tester.is_promise_rejected(), c"tester.IsPromiseRejected()");
        check_eq!(1, local_state.alloc_count, c"1 == local_state.alloc_count");
        check_eq!(2, local_state.set_count, c"2 == local_state.set_count");
        check!(
            local_state.last_value.starts_with_str(c"ModuleDecoder: ".p()),
            c"local_state.last_value.starts_with(\"ModuleDecoder: \")"
        );
    }
    // A secondary (e.g. worker) Isolate uses the process-wide callbacks
    // registered via V8::set_crash_key_callbacks.
    {
        rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(ArrayBufferAllocator::new_default_allocator()));
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = allocator.get();
        let worker_isolate = Isolate::make(create_params);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(worker_isolate));
            let _handle_scope = rt::scoped(HandleScope::new(worker_isolate));
            let worker_context = Context::make(
                worker_isolate,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            rt::object!(context_scope = ContextScope::construct(worker_context));
            rt::object!(tester = StreamTester::construct(worker_isolate));
            tester.on_bytes_received(
                RUN_STREAM_STREAMING_ERROR_CRASH_KEY_REUSED_TRUNCATED_HEADER.p().cast(),
                rt::len(RUN_STREAM_STREAMING_ERROR_CRASH_KEY_REUSED_TRUNCATED_HEADER.p()),
            );
            tester.finish_stream();
            tester.run_compiler_tasks();
            check!(tester.is_promise_rejected(), c"tester.IsPromiseRejected()");
            check_eq!(1, local_state.alloc_count, c"1 == local_state.alloc_count");
            check_eq!(3, local_state.set_count, c"3 == local_state.set_count");
            let _cmp = cmp_eq_impl_str(c"StreamingDecoder failed".p(), local_state.last_value.p());
            rt::check!(_cmp, v8_fatal, c"\"StreamingDecoder failed\" == local_state.last_value");
        }
        worker_isolate.dispose();
    }
    // Eager baseline compilation failing after on_finished_stream (via
    // CompilationStateCallback -> do_sync<Fail>() in async mode, or synchronously
    // in on_finished_stream in single-threaded mode).
    if !FlagValues::WASM_JITLESS.to_value() {
        rt::object!(eager_compile = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_lazy_compilation.p(), false));
        rt::object!(
            tasks_scope = FlagScope::<i32>::construct(
                V8_FLAGS.p().wasm_num_compilation_tasks.p(),
                if V8_FLAGS.single_threaded.to_value() { 0 } else { V8_FLAGS.wasm_num_compilation_tasks.to_value() }
            )
        );
        rt::object!(tester = StreamTester::construct(isolate));
        let mut buffer = ZoneBuffer::new(tester.zone(), ZoneBuffer::INITIAL_SIZE);
        let sigs = rt::room!(TestSignatures);
        rt::object!(builder = WasmModuleBuilder::construct(tester.zone()));
        builder.add_function(TestSignatures::v_v()).emit(EXPR_I32_ADD);
        builder.write_to(buffer.p());
        tester.on_bytes_received(buffer.begin(), buffer.size());
        tester.finish_stream();
        tester.run_compiler_tasks();
        check!(tester.is_promise_rejected(), c"tester.IsPromiseRejected()");
        check_eq!(1, local_state.alloc_count, c"1 == local_state.alloc_count");
        check_eq!(4, local_state.set_count, c"4 == local_state.set_count");
        let expected_reason: Ptr<i8> = if V8_FLAGS.wasm_num_compilation_tasks.to_value() == 0 {
            c"CompilationState failed".p()
        } else {
            c"CompilationStateCallback failed".p()
        };
        let _cmp = cmp_eq_impl_str(expected_reason, local_state.last_value.p());
        rt::check!(_cmp, v8_fatal, c"expected_reason == local_state.last_value");
    }
    v8_initialization::V8::set_crash_key_callbacks(None, None);
    *RUN_STREAM_STREAMING_ERROR_CRASH_KEY_REUSED_STATE.p().m() = Ptr::null();
    check!(!V8::has_crash_key_callbacks(), c"!i::V8::HasCrashKeyCallbacks()");
    check!(
        !isolate.cast::<isolate::Isolate>().has_crash_key_string_callbacks(),
        c"!reinterpret_cast<i::Isolate*>(isolate)->HasCrashKeyStringCallbacks()"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_streaming_error_crash_key_reused(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_STREAMING_ERROR_CRASH_KEY_REUSED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_streaming_error_crash_key_reused_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_STREAMING_ERROR_CRASH_KEY_REUSED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncStreamingErrorCrashKeyReused".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2114)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2114), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2114), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest>(TestFactoryImpl::<StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest>::new_streaming_compilation_test_async_streaming_error_crash_key_reused_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_streaming_error_crash_key_reused(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_STREAMING_ERROR_CRASH_KEY_REUSED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_streaming_error_crash_key_reused_test_test_info() {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_STREAMING_ERROR_CRASH_KEY_REUSED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedStreamingErrorCrashKeyReused".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2114)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2114), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2114), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest>::new_streaming_compilation_test_single_threaded_streaming_error_crash_key_reused_test())).0).release().cast())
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
    pub unsafe fn destroy(&self) { self.last_value.destroy(); }
}

impl rt::Destroy for RunStreamStreamingErrorCrashKeyReusedState {
    #[inline(always)]
    unsafe fn destroy(this: *mut RunStreamStreamingErrorCrashKeyReusedState) {
        RunStreamStreamingErrorCrashKeyReusedState::destroy(&*this)
    }
}

pub static DUMMY_KEY: rt::Global<i32> = rt::Global::new(0);

pub static RUN_STREAM_STREAMING_ERROR_CRASH_KEY_REUSED_STATE: rt::Global<
    Ptr<RunStreamStreamingErrorCrashKeyReusedState>,
> = rt::Global::new(Ptr::null());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStreamStreamingErrorCrashKeyReusedClosure {
    pub _empty: u8,
}

impl RunStreamStreamingErrorCrashKeyReusedClosure {
    #[inline]
    pub unsafe fn __invoke(key: Ptr<i8>, size: CrashKeySize) -> Ptr<rt::c_void> { rt::zeroed!(Self).call(key, size) }

    pub unsafe fn __invoke_plain(p0: *const i8, p1: i32) -> *mut rt::c_void {
        Self::__invoke(Ptr::new(p0), CrashKeySize::from_raw(p1)).raw()
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(*const i8, i32) -> *mut rt::c_void> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, key: Ptr<i8>, size: CrashKeySize) -> Ptr<rt::c_void> {
        check_eq!(
            0,
            strcmp(key.raw(), c"v8-wasm-streaming-error".as_ptr()),
            c"0 == strcmp(key, \"v8-wasm-streaming-error\")"
        );
        let _cmp = matches!(size, CrashKeySize::Size1024);
        rt::check!(_cmp, v8_fatal, c"v8::CrashKeySize::Size1024 == size");
        let p = (*RUN_STREAM_STREAMING_ERROR_CRASH_KEY_REUSED_STATE.p()).alloc_count.p();
        *p.m() = (*p).wrapping_add(1);
        DUMMY_KEY.p().cast()
    }
}

pub static TRUNCATED_HEADER: rt::Const<[u8; 4]> = rt::Const::new([0, 1, 2, 3]);

pub static INVALID_HEADER: rt::Const<[u8; 8]> = rt::Const::new([0, 1, 2, 3, 4, 5, 6, 7]);

pub static RUN_STREAM_STREAMING_ERROR_CRASH_KEY_REUSED_TRUNCATED_HEADER: rt::Const<[u8; 4]> =
    rt::Const::new([0, 1, 2, 3]);

impl StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STREAMING_COMPILATION_TEST_ASYNC_STREAMING_ERROR_CRASH_KEY_REUSED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_STREAMING_ERROR_CRASH_KEY_REUSED_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncStreamingErrorCrashKeyReusedTestVtable {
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestSingleThreadedStreamingErrorCrashKeyReusedTestVtable {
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

/// Regression test for crbug.com/580857997: finishing a stream (success,
/// decoding/validation failure, baseline compilation failure, or
/// deserialization) must schedule a non-nestable foreground task rather than
/// completing synchronously inside an API interrupt.
pub unsafe fn run_stream_finish_stream_in_api_interrupt_is_deferred(
    platform: Ptr<MockPlatform>,
    isolate: Ptr<Isolate>,
) {
    rt::object!(no_cache = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_native_module_cache.p(), false));
    rt::object!(
        zone = Zone::construct(
            isolate.cast::<isolate::Isolate>().allocator(),
            c"RunStream_FinishStreamInApiInterruptIsDeferred".p()
        )
    );
    let mut valid_bytes = get_valid_module_bytes(zone);
    let mut cached_bytes = get_valid_compiled_module_bytes(isolate, zone, valid_bytes);
    let mut invalid_bytes = get_module_with_invalid_section(zone);
    let mut invalid_code_bytes = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    {
        let sigs = rt::room!(TestSignatures);
        rt::object!(builder = WasmModuleBuilder::construct(zone));
        builder
            .add_function(TestSignatures::v_v())
            .emit_code(initializer_list::of(&[EXPR_I32_ADD as u8, EXPR_END as u8]));
        builder.write_to(invalid_code_bytes.p());
    }
    rt::object!(success_tester = StreamTester::construct(isolate));
    // Pre-compile the functions so finish_stream() is the last finisher.
    success_tester.on_bytes_received(valid_bytes.begin(), valid_bytes.size());
    success_tester.run_compiler_tasks();
    check!(success_tester.is_promise_pending(), c"success_tester.IsPromisePending()");
    rt::object!(compile_error_tester = StreamTester::construct(isolate));
    {
        // Disable lazy compilation so the invalid function body fails in
        // CompilationState rather than ValidateFunctionsStreamingJob.
        rt::object!(eager_compile = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_lazy_compilation.p(), false));
        compile_error_tester.on_bytes_received(invalid_code_bytes.begin(), invalid_code_bytes.size());
        compile_error_tester.run_compiler_tasks();
        check!(compile_error_tester.is_promise_pending(), c"compile_error_tester.IsPromisePending()");
    }
    rt::object!(error_tester = StreamTester::construct(isolate));
    rt::object!(cached_tester = StreamTester::construct(isolate));
    cached_tester.set_has_compiled_module_bytes();
    rt::scoped!(unique_ptr<WasmModuleCompilation, default_delete<WasmModuleCompilation>>, interrupt_compilation = make_unique_wasm_module_compilation(Ptr::to(&mut WasmModuleObjectCompileOptions { builtins: CompileOptionsBuiltins::NONE as i32, imported_string_constants_module: Ptr::null(), source_url: string_view::new() })));
    interrupt_compilation.set_has_compiled_module_bytes();
    let mut data = InterruptData {
        platform,
        valid_bytes: valid_bytes.p(),
        cached_bytes: cached_bytes.p(),
        invalid_bytes: invalid_bytes.p(),
        success_tester,
        compile_error_tester,
        error_tester,
        cached_tester,
        interrupt_compilation: interrupt_compilation.get(),
        interrupt_compilation_resolved: false,
        interrupt_ran: false,
    };
    isolate.request_interrupt(
        Some(|isolate: *mut Isolate, raw_data: *mut rt::c_void| {
            let isolate = Ptr::new(isolate);
            let raw_data = Ptr::new(raw_data);
            let i_isolate = isolate.cast::<isolate::Isolate>();
            check!(i_isolate.is_executing_api_interrupt(), c"i_isolate->is_executing_api_interrupt()");
            let d = raw_data.cast::<InterruptData>();
            d.success_tester.finish_stream();
            check!(d.success_tester.is_promise_pending(), c"d->success_tester->IsPromisePending()");
            d.compile_error_tester.finish_stream();
            check!(d.compile_error_tester.is_promise_pending(), c"d->compile_error_tester->IsPromisePending()");
            d.error_tester.on_bytes_received(d.invalid_bytes.begin(), d.invalid_bytes.size());
            d.error_tester.finish_stream();
            check!(d.error_tester.is_promise_pending(), c"d->error_tester->IsPromisePending()");
            d.cached_tester.on_bytes_received(d.valid_bytes.begin(), d.valid_bytes.size());
            d.cached_tester.finish_stream_with_cached_module_bytes(vector_of(d.cached_bytes).to_vector());
            // Aborting after finish_stream_with_cached_module_bytes must be a no-op even
            // while the FinishCompilation task is still pending.
            rt::scoped(d.cached_tester.stream()).0.abort();
            check!(d.cached_tester.is_promise_pending(), c"d->cached_tester->IsPromisePending()");
            d.interrupt_compilation.on_bytes_received(d.valid_bytes.begin(), d.valid_bytes.size());
            d.interrupt_compilation.finish(
                isolate,
                Ptr::to(
                    &mut rt::scoped::<function<*const __policy_storage, *mut ModuleCachingInterface>>(rt::function!(
                        move |caching_interface: Ptr<ModuleCachingInterface>| {
                            check!(
                                caching_interface
                                    .cast::<CachingInterface>()
                                    .set_cached_compiled_module_bytes(span::from_value(vector_of(d.cached_bytes))),
                                c"caching_interface.SetCachedCompiledModuleBytes( base::VectorOf(*d->cached_bytes))"
                            );
                        }
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped::<function<*const __policy_storage, *mut VariantWasmModuleObject>>(rt::function!(
                        move |module_or_error: *mut VariantWasmModuleObject| {
                            let module_or_error = *module_or_error;
                            check!(
                                holds_alternative::<_, 0>(module_or_error),
                                c"std::holds_alternative<Local<v8::WasmModuleObject>>( module_or_error)"
                            );
                            d.m().interrupt_compilation_resolved = true;
                        }
                    ))
                    .0,
                ),
            );
            check!(!d.interrupt_compilation_resolved, c"!d->interrupt_compilation_resolved");
            // Pumping nestable tasks inside the interrupt must not execute the
            // non-nestable foreground completion tasks.
            d.platform.execute_nested_tasks();
            check!(d.success_tester.is_promise_pending(), c"d->success_tester->IsPromisePending()");
            check!(d.compile_error_tester.is_promise_pending(), c"d->compile_error_tester->IsPromisePending()");
            check!(d.error_tester.is_promise_pending(), c"d->error_tester->IsPromisePending()");
            check!(d.cached_tester.is_promise_pending(), c"d->cached_tester->IsPromisePending()");
            check!(!d.interrupt_compilation_resolved, c"!d->interrupt_compilation_resolved");
            d.m().interrupt_ran = true;
        }),
        data.p().cast(),
    );
    isolate.cast::<isolate::Isolate>().stack_guard().handle_interrupts(InterruptLevel::AnyEffect);
    check!(data.interrupt_ran, c"data.interrupt_ran");
    check!(success_tester.is_promise_pending(), c"success_tester.IsPromisePending()");
    check!(compile_error_tester.is_promise_pending(), c"compile_error_tester.IsPromisePending()");
    check!(error_tester.is_promise_pending(), c"error_tester.IsPromisePending()");
    check!(cached_tester.is_promise_pending(), c"cached_tester.IsPromisePending()");
    check!(!data.interrupt_compilation_resolved, c"!data.interrupt_compilation_resolved");
    success_tester.run_compiler_tasks();
    check!(success_tester.is_promise_fulfilled(), c"success_tester.IsPromiseFulfilled()");
    check!(compile_error_tester.is_promise_rejected(), c"compile_error_tester.IsPromiseRejected()");
    check!(error_tester.is_promise_rejected(), c"error_tester.IsPromiseRejected()");
    check!(cached_tester.is_promise_fulfilled(), c"cached_tester.IsPromiseFulfilled()");
    check!(data.interrupt_compilation_resolved, c"data.interrupt_compilation_resolved");
    // Also verify that StreamTester (like v8::WasmStreaming::finish) always
    // defers completion and failure to a foreground task even when JavaScript
    // execution is allowed on the Isolate (e.g. inside Blink's
    // ScriptForbiddenScope, which does not set DisallowJavascriptExecutionScope;
    // see crbug.com/590127500).
    rt::object!(normal_success_tester = StreamTester::construct(isolate));
    normal_success_tester.on_bytes_received(valid_bytes.begin(), valid_bytes.size());
    normal_success_tester.run_compiler_tasks();
    check!(normal_success_tester.is_promise_pending(), c"normal_success_tester.IsPromisePending()");
    rt::object!(normal_compile_error_tester = StreamTester::construct(isolate));
    {
        rt::object!(eager_compile = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_lazy_compilation.p(), false));
        normal_compile_error_tester.on_bytes_received(invalid_code_bytes.begin(), invalid_code_bytes.size());
        normal_compile_error_tester.run_compiler_tasks();
        check!(normal_compile_error_tester.is_promise_pending(), c"normal_compile_error_tester.IsPromisePending()");
    }
    rt::object!(normal_error_tester = StreamTester::construct(isolate));
    normal_error_tester.on_bytes_received(invalid_bytes.begin(), invalid_bytes.size());
    rt::object!(normal_cached_tester = StreamTester::construct(isolate));
    normal_cached_tester.set_has_compiled_module_bytes();
    normal_cached_tester.on_bytes_received(valid_bytes.begin(), valid_bytes.size());
    normal_success_tester.finish_stream();
    check!(normal_success_tester.is_promise_pending(), c"normal_success_tester.IsPromisePending()");
    normal_compile_error_tester.finish_stream();
    check!(normal_compile_error_tester.is_promise_pending(), c"normal_compile_error_tester.IsPromisePending()");
    normal_error_tester.finish_stream();
    check!(normal_error_tester.is_promise_pending(), c"normal_error_tester.IsPromisePending()");
    normal_cached_tester.finish_stream_with_cached_module_bytes(vector_of(cached_bytes.p()).to_vector());
    check!(normal_cached_tester.is_promise_pending(), c"normal_cached_tester.IsPromisePending()");
    normal_success_tester.run_compiler_tasks();
    check!(normal_success_tester.is_promise_fulfilled(), c"normal_success_tester.IsPromiseFulfilled()");
    check!(normal_compile_error_tester.is_promise_rejected(), c"normal_compile_error_tester.IsPromiseRejected()");
    check!(normal_error_tester.is_promise_rejected(), c"normal_error_tester.IsPromiseRejected()");
    check!(normal_cached_tester.is_promise_fulfilled(), c"normal_cached_tester.IsPromiseFulfilled()");
    // Conversely, WasmModuleCompilation::finish (which finishes cached-module
    // deserialization synchronously by default, see
    // TestDestroyDuringDeserializationFinish below) must still defer when
    // JavaScript execution is disallowed or inside an API interrupt.
    rt::scoped!(unique_ptr<WasmModuleCompilation, default_delete<WasmModuleCompilation>>, no_js_compilation = make_unique_wasm_module_compilation(Ptr::to(&mut WasmModuleObjectCompileOptions { builtins: CompileOptionsBuiltins::NONE as i32, imported_string_constants_module: Ptr::null(), source_url: string_view::new() })));
    no_js_compilation.set_has_compiled_module_bytes();
    no_js_compilation.on_bytes_received(valid_bytes.begin(), valid_bytes.size());
    let mut no_js_resolved = false;
    {
        rt::object!(no_js = DisallowJavascriptExecutionScope::construct(isolate, OnFailure::THROW_ON_FAILURE));
        no_js_compilation.finish(
            isolate,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut ModuleCachingInterface>>(rt::function!({
                    let cached_bytes = cached_bytes.p();
                    move |caching_interface: Ptr<ModuleCachingInterface>| {
                        check!(
                            caching_interface
                                .cast::<CachingInterface>()
                                .set_cached_compiled_module_bytes(span::from_value(vector_of(cached_bytes))),
                            c"caching_interface.SetCachedCompiledModuleBytes( base::VectorOf(cached_bytes))"
                        );
                    }
                }))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut VariantWasmModuleObject>>(rt::function!({
                    let no_js_resolved = no_js_resolved.p();
                    move |module_or_error: *mut VariantWasmModuleObject| {
                        let module_or_error = *module_or_error;
                        check!(
                            holds_alternative::<_, 0>(module_or_error),
                            c"std::holds_alternative<Local<v8::WasmModuleObject>>( module_or_error)"
                        );
                        *no_js_resolved.m() = true;
                    }
                }))
                .0,
            ),
        );
        check!(!no_js_resolved, c"!no_js_resolved");
    }
    platform.execute_tasks();
    check!(no_js_resolved, c"no_js_resolved");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest {
    pub unsafe fn test_body(&self) {
        // Regression test for crbug.com/580857997: finishing a stream (success,
        // decoding/validation failure, baseline compilation failure, or
        // deserialization) must schedule a non-nestable foreground task rather than
        // completing synchronously inside an API interrupt.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_finish_stream_in_api_interrupt_is_deferred(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_FINISH_STREAM_IN_API_INTERRUPT_IS_DEFERRED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_finish_stream_in_api_interrupt_is_deferred_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_FINISH_STREAM_IN_API_INTERRUPT_IS_DEFERRED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncFinishStreamInApiInterruptIsDeferred".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2227)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2227), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2227), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest>(TestFactoryImpl::<StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest>::new_streaming_compilation_test_async_finish_stream_in_api_interrupt_is_deferred_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest {
    pub unsafe fn test_body(&self) {
        // Regression test for crbug.com/580857997: finishing a stream (success,
        // decoding/validation failure, baseline compilation failure, or
        // deserialization) must schedule a non-nestable foreground task rather than
        // completing synchronously inside an API interrupt.
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_finish_stream_in_api_interrupt_is_deferred(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_FINISH_STREAM_IN_API_INTERRUPT_IS_DEFERRED_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_finish_stream_in_api_interrupt_is_deferred_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_FINISH_STREAM_IN_API_INTERRUPT_IS_DEFERRED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedFinishStreamInApiInterruptIsDeferred".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2227)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2227), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2227), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest>::new_streaming_compilation_test_single_threaded_finish_stream_in_api_interrupt_is_deferred_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptData {
    pub platform: Ptr<MockPlatform>,
    pub valid_bytes: Ptr<ZoneBuffer>,
    pub cached_bytes: Ptr<ZoneBuffer>,
    pub invalid_bytes: Ptr<ZoneBuffer>,
    pub success_tester: Ptr<StreamTester>,
    pub compile_error_tester: Ptr<StreamTester>,
    pub error_tester: Ptr<StreamTester>,
    pub cached_tester: Ptr<StreamTester>,
    pub interrupt_compilation: Ptr<WasmModuleCompilation>,
    pub interrupt_compilation_resolved: bool,
    pub interrupt_ran: bool,
}

impl StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_FINISH_STREAM_IN_API_INTERRUPT_IS_DEFERRED_TEST_VTABLE
        ));
        // Regression test for crbug.com/580857997: finishing a stream (success,
        // decoding/validation failure, baseline compilation failure, or
        // deserialization) must schedule a non-nestable foreground task rather than
        // completing synchronously inside an API interrupt.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_FINISH_STREAM_IN_API_INTERRUPT_IS_DEFERRED_TEST_VTABLE
        ));
        // Regression test for crbug.com/580857997: finishing a stream (success,
        // decoding/validation failure, baseline compilation failure, or
        // deserialization) must schedule a non-nestable foreground task rather than
        // completing synchronously inside an API interrupt.
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncFinishStreamInApiInterruptIsDeferredTestVtable {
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
        type_info: ptr::null(),
        slots: StreamingCompilationTestSingleThreadedFinishStreamInApiInterruptIsDeferredTestVtable {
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

pub unsafe fn run_stream_test_destroy_during_deserialization_finish(
    platform: Ptr<MockPlatform>,
    isolate: Ptr<Isolate>,
) {
    rt::object!(no_cache = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_native_module_cache.p(), false));
    rt::object!(
        zone = Zone::construct(
            isolate.cast::<isolate::Isolate>().allocator(),
            c"RunStream_TestDestroyDuringDeserializationFinish".p()
        )
    );
    let wire_bytes = get_valid_module_bytes(zone);
    let mut module_bytes = get_valid_compiled_module_bytes(isolate, zone, wire_bytes);
    rt::scoped!(unique_ptr<WasmModuleCompilation, default_delete<WasmModuleCompilation>>, compilation = make_unique_wasm_module_compilation(Ptr::to(&mut WasmModuleObjectCompileOptions { builtins: CompileOptionsBuiltins::NONE as i32, imported_string_constants_module: Ptr::null(), source_url: string_view::new() })));
    compilation.set_has_compiled_module_bytes();
    compilation.on_bytes_received(wire_bytes.begin(), wire_bytes.size());
    let mut resolved = false;
    compilation.finish(
        isolate,
        Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *mut ModuleCachingInterface>>(rt::function!({
                let module_bytes = module_bytes.p();
                move |caching_interface: Ptr<ModuleCachingInterface>| {
                    check!(
                        caching_interface
                            .cast::<CachingInterface>()
                            .set_cached_compiled_module_bytes(span::from_value(vector_of(module_bytes))),
                        c"caching_interface.SetCachedCompiledModuleBytes( base::VectorOf(module_bytes))"
                    );
                    // Allocate and fill a buffer of sizeof(StreamingDecoder) after
                    // {finish_compile} has dropped {AsyncCompileJob::stream} and
                    // {resolution_callback} has destroyed {compilation}.
                    rt::scoped!(
                        UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>,
                        overwrite = make_unique_with_n::<u8>(size_of::<StreamingDecoder>())
                    );
                    rt::memset_inline(overwrite.get().cast::<rt::c_void>(), 0xaai32, size_of::<StreamingDecoder>());
                }
            }))
            .0,
        ),
        Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *mut VariantWasmModuleObject>>(rt::function!({
                let resolved = resolved.p();
                let compilation = compilation.p();
                move |module_or_error: *mut VariantWasmModuleObject| {
                    let module_or_error = *module_or_error;
                    check!(
                        holds_alternative::<_, 0>(module_or_error),
                        c"std::holds_alternative<Local<v8::WasmModuleObject>>( module_or_error)"
                    );
                    *resolved.m() = true;
                    compilation.reset::<(), (), (), ()>(Ptr::null());
                }
            }))
            .0,
        ),
    );
    check!(resolved, c"resolved");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_destroy_during_deserialization_finish(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_ASYNC_TEST_DESTROY_DURING_DESERIALIZATION_FINISH_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_async_test_destroy_during_deserialization_finish_test_test_info() {
    *STREAMING_COMPILATION_TEST_ASYNC_TEST_DESTROY_DURING_DESERIALIZATION_FINISH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestDestroyDuringDeserializationFinish".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2426)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2426), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2426), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest>(TestFactoryImpl::<StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest>::new_streaming_compilation_test_async_test_destroy_during_deserialization_finish_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.memory_balancer.to_value() {
            return;
        }
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(reduced_tiering_budget = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1));
        run_stream_test_destroy_during_deserialization_finish(self.mock_platform(), isolate);
    }
}

pub static STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESTROY_DURING_DESERIALIZATION_FINISH_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_streaming_compilation_test_single_threaded_test_destroy_during_deserialization_finish_test_test_info()
 {
    *STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESTROY_DURING_DESERIALIZATION_FINISH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedTestDestroyDuringDeserializationFinish".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2426)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2426), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-compilation-unittest.cc".p(), 2426), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest>(TestFactoryImpl::<StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest>::new_streaming_compilation_test_single_threaded_test_destroy_during_deserialization_finish_test())).0).release().cast())
    };
}

impl StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_ASYNC_TEST_DESTROY_DURING_DESERIALIZATION_FINISH_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STREAMING_COMPILATION_TEST_SINGLE_THREADED_TEST_DESTROY_DURING_DESERIALIZATION_FINISH_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: StreamingCompilationTestAsyncTestDestroyDuringDeserializationFinishTestVtable {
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
        type_info: ptr::null(),
        slots: StreamingCompilationTestSingleThreadedTestDestroyDuringDeserializationFinishTestVtable {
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
