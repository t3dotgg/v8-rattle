// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/shared_ptr.h

use crate::imports::{__Cr_dtor_ae4bc, __libcpp_verbose_abort_ade8d, __release_weak};
use crate::include::v8_internal::BackingStoreBase;
use crate::include::v8_platform::{TaskPriority, TaskRunner};
use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__functional::function::{__Cr_function_7c2b3, __Cr_function_fn_d0930};
use crate::lib::__functional::hash::__Cr_hash_1c9ed;
use crate::lib::__memory::allocation_guard::__allocation_guard_c650;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::pointer_traits::pointer_traits;
use crate::lib::__memory::shared_count::__shared_weak_count;
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, __Cr_default_delete_c09b7, __Cr_unique_ptr_3dab3};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_JsType};
use crate::lib::string::string;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::uobject::UMemory;
use crate::lib::typeinfo::type_info;
use crate::src::base::virtual_address_space_page_allocator::VirtualAddressSpacePageAllocator;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api::{
    CustomInSandboxAllocator, MetricsRecorder, TestWasmAbortStreamingAfterContextDisposal_Resolver,
};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api_array_buffer::{DummyAllocator, NullptrAllocator};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_profile_generator::MockPlatform_MockTaskRunner;
#[cfg(feature = "fuzzers")]
use crate::test_::fuzzer::wasm::async_::AsyncFuzzerResolver;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::RarityState;
#[cfg(feature = "shell")]
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
#[cfg(feature = "shell")]
use crate::src::d8::d8::{ModuleEmbedderData, Worker};
#[cfg(feature = "shell")]
use crate::src::d8::d8_platforms::DelayedTasksPlatform_DelayedTaskRunner;
#[cfg(feature = "testing")]
use crate::lib::__filesystem::path::path;
#[cfg(feature = "testing")]
use crate::src::wasm::c_api::{FuncData, ManagedData};
#[cfg(feature = "testing")]
use crate::test_::inspector::frontend_channel::FrontendChannelImpl;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_cardinalities::CardinalityInterface;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    Expectation, ExpectationBase, TypedExpectation,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGeneratorInterface, ParamGeneratorInterface_SharedFlag, ParameterizedTestSuiteInfo_TestInfo,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::RE;
#[cfg(feature = "tests")]
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::LocationReference;
#[cfg(feature = "unittests")]
use crate::lib::__functional::function::{
    __Cr_function_fn_1027a, __Cr_function_fn_3eedd, __Cr_function_fn_96194, __Cr_function_fn_ccfbc,
};
#[cfg(feature = "unittests")]
use crate::lib::__memory::allocator::{
    __Cr_allocator_TestInfo_02f6d, __Cr_allocator_TestInfo_03725, __Cr_allocator_TestInfo_03bda,
    __Cr_allocator_TestInfo_08381, __Cr_allocator_TestInfo_16fe0, __Cr_allocator_TestInfo_1baa7,
    __Cr_allocator_TestInfo_2769f, __Cr_allocator_TestInfo_29417, __Cr_allocator_TestInfo_2a370,
    __Cr_allocator_TestInfo_2bc8e, __Cr_allocator_TestInfo_2e4cc, __Cr_allocator_TestInfo_3aea8,
    __Cr_allocator_TestInfo_48c29, __Cr_allocator_TestInfo_4c84b, __Cr_allocator_TestInfo_57a7f,
    __Cr_allocator_TestInfo_5a27d, __Cr_allocator_TestInfo_68337, __Cr_allocator_TestInfo_69acc,
    __Cr_allocator_TestInfo_6ec58, __Cr_allocator_TestInfo_7b14f, __Cr_allocator_TestInfo_8421e,
    __Cr_allocator_TestInfo_852db, __Cr_allocator_TestInfo_a1017, __Cr_allocator_TestInfo_a8881,
    __Cr_allocator_TestInfo_aa4be, __Cr_allocator_TestInfo_c1c24, __Cr_allocator_TestInfo_ca397,
    __Cr_allocator_TestInfo_d9e41, __Cr_allocator_TestInfo_e2b66, __Cr_allocator_TestInfo_e8c84,
    __Cr_allocator_TestInfo_ef386, __Cr_allocator_TestInfo_f2e39, __Cr_allocator_TestInfo_f7635, allocator_State,
};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    tuple_016c, tuple_ParameterType_i32, tuple_ValueType_SharedFlag, tuple_ValueType_bool_SharedFlag, tuple_bool_bool,
    tuple_ce01, tuple_d5eb, tuple_i32_TestCaseData,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::utils::random_number_generator_unittest::RandomNumberGeneratorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::backend::turboshaft_instruction_selector_unittest::{
    TurboshaftInstructionSelectorAddSub128Test, TurboshaftInstructionSelectorBranchIfOverflowTest,
    TurboshaftInstructionSelectorChangeInt32ToInt64Test, TurboshaftInstructionSelectorChangeUint32ToUint64Test,
    TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, TurboshaftInstructionSelectorMemoryAccessTest,
    TurboshaftInstructionSelectorSIMDArchShuffleTest, TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
    TurboshaftInstructionSelectorSIMDSwizzleConstantTest, TurboshaftInstructionSelectorTestWithParam_MachineType,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::common_operator_unittest::{CommonSharedOperatorTest, SharedOperator};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::js_operator_unittest::JSSharedOperatorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::machine_operator_unittest::{MachineLoadOperatorTest, MachineStoreOperatorTest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::SlotConstraintTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::simplified_operator_unittest::{
    PureOperator, SimplifiedElementAccessOperatorTest, SimplifiedPureOperatorTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    BoundedLoop, BoundedPartialLoop, LoopUnrollingAnalyzerPartialUnrollTest, LoopUnrollingAnalyzerSmallLoopTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler_dispatcher::compiler_dispatcher_unittest::MockPlatform_MockForegroundTaskRunner;
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::microtask_queue_unittest::{MicrotaskQueueTest, MicrotaskQueueTestConfig};
#[cfg(feature = "unittests")]
use crate::test_::unittests::flags::flag_definitions_unittest::{ExperimentalFlagImplicationTest, FlagAndName};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::gc_invoker_unittest::MockTaskRunner;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_unittest::DeleteNative;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_generator_unittest::BytecodeGeneratorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_positions_unittest::{SourcePositionTest, TestCaseData};
#[cfg(feature = "unittests")]
use crate::test_::unittests::libplatform::default_platform_unittest::DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::managed_unittest::{DeleteCounter, WithSharedManagedTag};
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::value_serializer_unittest::{
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::sandbox::bytecode_verifier_unittest::BytecodeVerifierForbiddenRuntimeFunctionTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    FunctionBodyDecoderTestAtomicInvalid, FunctionBodyDecoderTestAtomicInvalidPacked,
    FunctionBodyDecoderTestAtomicRMWInvalid, FunctionBodyDecoderTestOnBothMemoryTypes, FunctionBodyDecoderTestTable64,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::memory_protection_unittest::ParameterizedMemoryProtectionTestWithSignalHandling;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::streaming_decoder_unittest::EmptyResolver;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::trap_handler_native_unittest::{TrapHandlerStyle, TrapHandlerTest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_compile_module::WasmCompileHelper_TestResolver;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_metrics_unittest::CompileResolver;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::MockCompilationResolver;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_usecounters::{CompileType, WasmUseCounterTest};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::flat_hash_map_string_f9bb;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    Action, OnceAction, OnceAction_IgnoreIncomingArguments, OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
    ReturnAction_Impl_State, ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
    ReturnAction_Maybe_u32_Impl_Maybe_u32_State, ReturnAction_Maybe_u32_OnceImpl_Maybe_u32, ReturnAction_OnceImpl,
    testing_OnceAction_fn_a9deb, testing_OnceAction_fn_b5201,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    internal_TypedExpectation_fn_0a38c, internal_TypedExpectation_fn_288ca, internal_TypedExpectation_fn_2d598,
    internal_TypedExpectation_fn_40b6e, internal_TypedExpectation_fn_466db, internal_TypedExpectation_fn_4ad7a,
    internal_TypedExpectation_fn_51e9f, internal_TypedExpectation_fn_93854, internal_TypedExpectation_fn_94e9d,
    internal_TypedExpectation_fn_a107c, internal_TypedExpectation_fn_bd0b6, internal_TypedExpectation_fn_d81f1,
    internal_TypedExpectation_fn_e2b09, internal_TypedExpectation_fn_e88a1, internal_TypedExpectation_fn_f1f5f,
};
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Runtime::{
    Backend_AwaitPromiseCallback, Backend_CallFunctionOnCallback, Backend_EvaluateCallback, Backend_RunScriptCallback,
};
#[cfg(feature = "v8")]
use crate::imports::__Cr_lock_ee4ed;
#[cfg(feature = "v8")]
use crate::include::cppgc::default_platform::DefaultPlatform;
#[cfg(feature = "v8")]
use crate::include::v8_array_buffer::{ArrayBuffer_Allocator, BackingStore};
#[cfg(feature = "v8")]
use crate::include::v8_maybe::Maybe;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::include::v8_wasm::WasmStreaming;
#[cfg(feature = "v8")]
use crate::lib::__compare::compare_three_way::compare_three_way;
#[cfg(feature = "v8")]
use crate::lib::__memory::allocation_guard::{__allocation_guard_bd16, __allocation_guard_fa51};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::{
    __Cr_vector_Chunk_72ce0, __Cr_vector_Chunk_9d677, __Cr_vector_Chunk_a85c2, __Cr_vector_Chunk_c13ac,
};
#[cfg(feature = "v8")]
use crate::lib::regex::__empty_state_i8;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::common::unicode::brkiter::BreakIterator;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::coll::Collator;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::dtitvfmt::DateIntervalFormat;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::listformatter::ListFormatter;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::LocalizedNumberFormatter;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::reldatefmt::RelativeDateTimeFormatter;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::smpdtfmt::SimpleDateFormat;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Instant::Instant;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime;
#[cfg(feature = "v8")]
use crate::src::base::unique_array::UniqueArray;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
use crate::src::compiler::graph_reducer::Reduction;
#[cfg(feature = "v8")]
use crate::src::compiler::js_heap_broker::JSHeapBroker;
#[cfg(feature = "v8")]
use crate::src::compiler::osr::OsrHelper;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_operator::ElementAccess;
#[cfg(feature = "v8")]
use crate::src::copies::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_9d0a_VTABLE, __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE,
    __shared_ptr_emplace_string_allocator_string_VTABLE,
    shared_ptr_FastApiData_array___shared_ptr_default_delete_FastApiData_array_FastApiData,
};
#[cfg(feature = "v8")]
use crate::src::debug::debug_coverage::Coverage;
#[cfg(feature = "v8")]
use crate::src::diagnostics::compilation_statistics::CompilationStatistics;
#[cfg(feature = "v8")]
use crate::src::execution::futex_emulation::FutexManagedObjectWaitList;
#[cfg(feature = "v8")]
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_heap::CppgcPlatformAdapter;
#[cfg(feature = "v8")]
use crate::src::inspector::injected_script::{EvaluateCallback, InjectedScript};
#[cfg(feature = "v8")]
use crate::src::inspector::inspected_context::InspectedContext;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_AsyncCallbacks;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl_EvaluateScope_CancelToken;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_runtime_agent_impl::EvaluateCallbackWrapper;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame, V8StackTraceImpl};
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_job::DefaultJobState;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunner;
#[cfg(feature = "v8")]
use crate::src::logging::counters::Counters;
#[cfg(feature = "v8")]
use crate::src::logging::metrics::Recorder;
#[cfg(feature = "v8")]
use crate::src::objects::intl_objects::IcuBreakIteratorWithText;
#[cfg(feature = "v8")]
use crate::src::objects::js_display_names::DisplayNamesInternal;
#[cfg(feature = "v8")]
use crate::src::objects::js_plural_rules_internal::PluralRulesInternal;
#[cfg(feature = "v8")]
use crate::src::parsing::scanner_character_streams::ChunkedStream_Chunk;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime::Runtime_FunctionId;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_test::CodeCacheForTesting;
#[cfg(feature = "v8")]
use crate::src::sandbox::sandbox::DefaultInSandboxAllocator;
#[cfg(feature = "v8")]
use crate::src::tasks::operations_barrier::OperationsBarrier;
#[cfg(feature = "v8")]
use crate::src::wasm::streaming_decoder::{StreamingDecoder, StreamingDecoder_SectionBuffer};
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_coverage::WasmModuleCoverageData;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{FastApiData, NativeModule, NativeModuleWireBytesStorage};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::CompilationResultResolver;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_js::{
    AsyncCompilationResolver, AsyncInstantiateCompileResultResolver, WasmModuleCompilation_Impl_Resolver,
};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{AddressType, WasmModule};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::WasmDispatchTableData;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;

#[inline]
pub unsafe fn __throw_bad_weak_ptr() -> ! {
    __libcpp_verbose_abort_ade8d(c"bad_weak_ptr was thrown in -fno-exceptions mode".as_ptr())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer<_Tp, _Dp, _Alloc> {
    pub base: __shared_weak_count,
    pub __ptr_: _Tp,
    pub _of: std::marker::PhantomData<(_Dp, _Alloc)>,
}

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_e410 = __shared_ptr_pointer<
    *mut flat_hash_map_string_f9bb,
    __Cr_default_delete_b7b17<flat_hash_map_string_f9bb>,
    allocator<flat_hash_map_string_f9bb>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_vtable<_Tp, _Dp, _Alloc> {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer<_Tp, _Dp, _Alloc>),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer<_Tp, _Dp, _Alloc>),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer<_Tp, _Dp, _Alloc>),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer<_Tp, _Dp, _Alloc>, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer<_Tp, _Dp, _Alloc>),
    pub _of: std::marker::PhantomData<(_Dp, _Alloc)>,
}

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_e410_vtable = __shared_ptr_pointer_vtable<
    *mut flat_hash_map_string_f9bb,
    __Cr_default_delete_b7b17<flat_hash_map_string_f9bb>,
    allocator<flat_hash_map_string_f9bb>,
>;

impl<_Tp: Copy, _Dp: Copy, T: Copy> __shared_ptr_pointer<_Tp, _Dp, allocator<T>> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }

    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator::<__shared_ptr_pointer<_Tp, _Dp, allocator<T>>>::new::<T>(allocator::<T> {
            _empty: 0,
            _of: std::marker::PhantomData,
        });
        allocator::<__shared_ptr_pointer<_Tp, _Dp, allocator<T>>>::__Cr_deallocate_T_usize_9d1a1(
            &raw mut a,
            pointer_traits::<*mut __shared_ptr_pointer<_Tp, _Dp, allocator<T>>>::pointer_to(this),
            1,
        );
    }
}

pub type __shared_ptr_pointer_i8_ptr_822f =
    __shared_ptr_pointer<*mut i8, __Cr_default_delete_c09b7<[i8; 0]>, allocator<[i8; 0]>>;

pub type __shared_ptr_pointer_i8_ptr_822f_vtable =
    __shared_ptr_pointer_vtable<*mut i8, __Cr_default_delete_c09b7<[i8; 0]>, allocator<[i8; 0]>>;

#[cfg(feature = "testing")]
pub type __shared_ptr_pointer_f09c = __shared_ptr_pointer<
    *const CardinalityInterface,
    shared_ptr___shared_ptr_default_delete<CardinalityInterface, CardinalityInterface>,
    allocator<CardinalityInterface>,
>;

#[cfg(feature = "testing")]
pub type __shared_ptr_pointer_f09c_vtable = __shared_ptr_pointer_vtable<
    *const CardinalityInterface,
    shared_ptr___shared_ptr_default_delete<CardinalityInterface, CardinalityInterface>,
    allocator<CardinalityInterface>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_const_RE_ptr_636d =
    __shared_ptr_pointer<*const RE, shared_ptr___shared_ptr_default_delete<RE, RE>, allocator<RE>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_const_RE_ptr_636d_vtable =
    __shared_ptr_pointer_vtable<*const RE, shared_ptr___shared_ptr_default_delete<RE, RE>, allocator<RE>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_1d1f = __shared_ptr_pointer<
    *mut MockTaskRunner,
    shared_ptr___shared_ptr_default_delete<TaskRunner, MockTaskRunner>,
    allocator<MockTaskRunner>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_1d1f_vtable = __shared_ptr_pointer_vtable<
    *mut MockTaskRunner,
    shared_ptr___shared_ptr_default_delete<TaskRunner, MockTaskRunner>,
    allocator<MockTaskRunner>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_62d0 = __shared_ptr_pointer<
    *mut IncrementalMarkingSchedule,
    __Cr_default_delete_b7b17<IncrementalMarkingSchedule>,
    allocator<IncrementalMarkingSchedule>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_62d0_vtable = __shared_ptr_pointer_vtable<
    *mut IncrementalMarkingSchedule,
    __Cr_default_delete_b7b17<IncrementalMarkingSchedule>,
    allocator<IncrementalMarkingSchedule>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_0a70 =
    __shared_ptr_pointer<*mut BreakIterator, __Cr_default_delete_b7b17<BreakIterator>, allocator<BreakIterator>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_0a70_vtable =
    __shared_ptr_pointer_vtable<*mut BreakIterator, __Cr_default_delete_b7b17<BreakIterator>, allocator<BreakIterator>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_Collator_ptr_0828 =
    __shared_ptr_pointer<*mut Collator, __Cr_default_delete_b7b17<Collator>, allocator<Collator>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_Collator_ptr_0828_vtable =
    __shared_ptr_pointer_vtable<*mut Collator, __Cr_default_delete_b7b17<Collator>, allocator<Collator>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_71ef = __shared_ptr_pointer<
    *mut DateIntervalFormat,
    __Cr_default_delete_b7b17<DateIntervalFormat>,
    allocator<DateIntervalFormat>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_71ef_vtable = __shared_ptr_pointer_vtable<
    *mut DateIntervalFormat,
    __Cr_default_delete_b7b17<DateIntervalFormat>,
    allocator<DateIntervalFormat>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_a244 = __shared_ptr_pointer<
    *mut ListFormatter,
    shared_ptr___shared_ptr_default_delete<ListFormatter, ListFormatter>,
    allocator<ListFormatter>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_a244_vtable = __shared_ptr_pointer_vtable<
    *mut ListFormatter,
    shared_ptr___shared_ptr_default_delete<ListFormatter, ListFormatter>,
    allocator<ListFormatter>,
>;

pub type __shared_ptr_pointer_Locale_ptr_4ded =
    __shared_ptr_pointer<*mut Locale, shared_ptr___shared_ptr_default_delete<Locale, Locale>, allocator<Locale>>;

pub type __shared_ptr_pointer_Locale_ptr_4ded_vtable =
    __shared_ptr_pointer_vtable<*mut Locale, shared_ptr___shared_ptr_default_delete<Locale, Locale>, allocator<Locale>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_9833 = __shared_ptr_pointer<
    *mut SimpleDateFormat,
    __Cr_default_delete_b7b17<SimpleDateFormat>,
    allocator<SimpleDateFormat>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_9833_vtable = __shared_ptr_pointer_vtable<
    *mut SimpleDateFormat,
    __Cr_default_delete_b7b17<SimpleDateFormat>,
    allocator<SimpleDateFormat>,
>;

pub type __shared_ptr_pointer_i32_ptr_5ba0 =
    __shared_ptr_pointer<*mut i32, shared_ptr___shared_ptr_default_delete<i32, i32>, allocator<i32>>;

pub type __shared_ptr_pointer_i32_ptr_5ba0_vtable =
    __shared_ptr_pointer_vtable<*mut i32, shared_ptr___shared_ptr_default_delete<i32, i32>, allocator<i32>>;

#[cfg(feature = "redline")]
pub type __shared_ptr_pointer_Program_ptr_214f =
    __shared_ptr_pointer<*mut Program, shared_ptr___shared_ptr_default_delete<Program, Program>, allocator<Program>>;

#[cfg(feature = "redline")]
pub type __shared_ptr_pointer_Program_ptr_214f_vtable = __shared_ptr_pointer_vtable<
    *mut Program,
    shared_ptr___shared_ptr_default_delete<Program, Program>,
    allocator<Program>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_8991 = __shared_ptr_pointer<
    *mut __empty_state_i8,
    shared_ptr___shared_ptr_default_delete<__empty_state_i8, __empty_state_i8>,
    allocator<__empty_state_i8>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_8991_vtable = __shared_ptr_pointer_vtable<
    *mut __empty_state_i8,
    shared_ptr___shared_ptr_default_delete<__empty_state_i8, __empty_state_i8>,
    allocator<__empty_state_i8>,
>;

pub type __shared_ptr_pointer_vector_u8_ptr_2732 = __shared_ptr_pointer<
    *mut vector_JsType,
    shared_ptr___shared_ptr_default_delete<vector_JsType, vector_JsType>,
    allocator<vector_JsType>,
>;

pub type __shared_ptr_pointer_vector_u8_ptr_2732_vtable = __shared_ptr_pointer_vtable<
    *mut vector_JsType,
    shared_ptr___shared_ptr_default_delete<vector_JsType, vector_JsType>,
    allocator<vector_JsType>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_Duration_ptr_5809 =
    __shared_ptr_pointer<*mut Duration, __Cr_default_delete_b7b17<Duration>, allocator<Duration>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_Duration_ptr_5809_vtable =
    __shared_ptr_pointer_vtable<*mut Duration, __Cr_default_delete_b7b17<Duration>, allocator<Duration>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_Instant_ptr_822d =
    __shared_ptr_pointer<*mut Instant, __Cr_default_delete_b7b17<Instant>, allocator<Instant>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_Instant_ptr_822d_vtable =
    __shared_ptr_pointer_vtable<*mut Instant, __Cr_default_delete_b7b17<Instant>, allocator<Instant>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_PlainDate_ptr_93a6 =
    __shared_ptr_pointer<*mut PlainDate, __Cr_default_delete_b7b17<PlainDate>, allocator<PlainDate>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_PlainDate_ptr_93a6_vtable =
    __shared_ptr_pointer_vtable<*mut PlainDate, __Cr_default_delete_b7b17<PlainDate>, allocator<PlainDate>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_7b24 =
    __shared_ptr_pointer<*mut PlainDateTime, __Cr_default_delete_b7b17<PlainDateTime>, allocator<PlainDateTime>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_7b24_vtable =
    __shared_ptr_pointer_vtable<*mut PlainDateTime, __Cr_default_delete_b7b17<PlainDateTime>, allocator<PlainDateTime>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_d801 =
    __shared_ptr_pointer<*mut PlainMonthDay, __Cr_default_delete_b7b17<PlainMonthDay>, allocator<PlainMonthDay>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_d801_vtable =
    __shared_ptr_pointer_vtable<*mut PlainMonthDay, __Cr_default_delete_b7b17<PlainMonthDay>, allocator<PlainMonthDay>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_PlainTime_ptr_8013 =
    __shared_ptr_pointer<*mut PlainTime, __Cr_default_delete_b7b17<PlainTime>, allocator<PlainTime>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_PlainTime_ptr_8013_vtable =
    __shared_ptr_pointer_vtable<*mut PlainTime, __Cr_default_delete_b7b17<PlainTime>, allocator<PlainTime>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_97fc =
    __shared_ptr_pointer<*mut PlainYearMonth, __Cr_default_delete_b7b17<PlainYearMonth>, allocator<PlainYearMonth>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_97fc_vtable = __shared_ptr_pointer_vtable<
    *mut PlainYearMonth,
    __Cr_default_delete_b7b17<PlainYearMonth>,
    allocator<PlainYearMonth>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_2e3b =
    __shared_ptr_pointer<*mut ZonedDateTime, __Cr_default_delete_b7b17<ZonedDateTime>, allocator<ZonedDateTime>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_2e3b_vtable =
    __shared_ptr_pointer_vtable<*mut ZonedDateTime, __Cr_default_delete_b7b17<ZonedDateTime>, allocator<ZonedDateTime>>;

#[cfg(feature = "testing")]
pub type __shared_ptr_pointer_Expectation_ptr_f419 = __shared_ptr_pointer<
    *mut Expectation,
    shared_ptr___shared_ptr_default_delete<Expectation, Expectation>,
    allocator<Expectation>,
>;

#[cfg(feature = "testing")]
pub type __shared_ptr_pointer_Expectation_ptr_f419_vtable = __shared_ptr_pointer_vtable<
    *mut Expectation,
    shared_ptr___shared_ptr_default_delete<Expectation, Expectation>,
    allocator<Expectation>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_15a0 = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<bool>,
    shared_ptr_de95___shared_ptr_default_delete_f507,
    allocator<ParamGeneratorInterface<bool>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_15a0_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<bool>,
    shared_ptr_de95___shared_ptr_default_delete_f507,
    allocator<ParamGeneratorInterface<bool>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_2e81 = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<i32>,
    shared_ptr_0604___shared_ptr_default_delete_5967,
    allocator<ParamGeneratorInterface<i32>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_2e81_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<i32>,
    shared_ptr_0604___shared_ptr_default_delete_5967,
    allocator<ParamGeneratorInterface<i32>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_9dd7 = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<path>,
    shared_ptr_b022___shared_ptr_default_delete_3659,
    allocator<ParamGeneratorInterface<path>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_9dd7_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<path>,
    shared_ptr_b022___shared_ptr_default_delete_3659,
    allocator<ParamGeneratorInterface<path>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_f210 = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<tuple_bool_bool>,
    shared_ptr_34b6___shared_ptr_default_delete_1a02,
    allocator<ParamGeneratorInterface<tuple_bool_bool>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_f210_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<tuple_bool_bool>,
    shared_ptr_34b6___shared_ptr_default_delete_1a02,
    allocator<ParamGeneratorInterface<tuple_bool_bool>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_aade = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<tuple_i32_TestCaseData>,
    shared_ptr_ef2c___shared_ptr_default_delete_c0a8,
    allocator<ParamGeneratorInterface<tuple_i32_TestCaseData>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_aade_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<tuple_i32_TestCaseData>,
    shared_ptr_ef2c___shared_ptr_default_delete_c0a8,
    allocator<ParamGeneratorInterface<tuple_i32_TestCaseData>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_f51d = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<tuple_d5eb>,
    shared_ptr_9389___shared_ptr_default_delete_5456,
    allocator<ParamGeneratorInterface<tuple_d5eb>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_f51d_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<tuple_d5eb>,
    shared_ptr_9389___shared_ptr_default_delete_5456,
    allocator<ParamGeneratorInterface<tuple_d5eb>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_5f8f = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<tuple_ce01>,
    shared_ptr_297a___shared_ptr_default_delete_9fda,
    allocator<ParamGeneratorInterface<tuple_ce01>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_5f8f_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<tuple_ce01>,
    shared_ptr_297a___shared_ptr_default_delete_9fda,
    allocator<ParamGeneratorInterface<tuple_ce01>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_6c58 = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<tuple_016c>,
    shared_ptr_db56___shared_ptr_default_delete_53e1,
    allocator<ParamGeneratorInterface<tuple_016c>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_6c58_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<tuple_016c>,
    shared_ptr_db56___shared_ptr_default_delete_53e1,
    allocator<ParamGeneratorInterface<tuple_016c>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_cb1e = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<tuple_ParameterType_i32>,
    shared_ptr_49e9___shared_ptr_default_delete_3b5c,
    allocator<ParamGeneratorInterface<tuple_ParameterType_i32>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_cb1e_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<tuple_ParameterType_i32>,
    shared_ptr_49e9___shared_ptr_default_delete_3b5c,
    allocator<ParamGeneratorInterface<tuple_ParameterType_i32>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_62c3 = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<tuple_ValueType_bool_SharedFlag>,
    shared_ptr_0dfe___shared_ptr_default_delete_a10e,
    allocator<ParamGeneratorInterface<tuple_ValueType_bool_SharedFlag>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_62c3_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<tuple_ValueType_bool_SharedFlag>,
    shared_ptr_0dfe___shared_ptr_default_delete_a10e,
    allocator<ParamGeneratorInterface<tuple_ValueType_bool_SharedFlag>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_56bf = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<tuple_ValueType_SharedFlag>,
    shared_ptr_fa03___shared_ptr_default_delete_62c4,
    allocator<ParamGeneratorInterface<tuple_ValueType_SharedFlag>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_56bf_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<tuple_ValueType_SharedFlag>,
    shared_ptr_fa03___shared_ptr_default_delete_62c4,
    allocator<ParamGeneratorInterface<tuple_ValueType_SharedFlag>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_bd4e = __shared_ptr_pointer<
    *mut ParamGeneratorInterface_SharedFlag,
    shared_ptr___shared_ptr_default_delete<ParamGeneratorInterface_SharedFlag, ParamGeneratorInterface_SharedFlag>,
    allocator<ParamGeneratorInterface_SharedFlag>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_bd4e_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface_SharedFlag,
    shared_ptr___shared_ptr_default_delete<ParamGeneratorInterface_SharedFlag, ParamGeneratorInterface_SharedFlag>,
    allocator<ParamGeneratorInterface_SharedFlag>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_582a = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<FlagAndName>,
    shared_ptr_7843___shared_ptr_default_delete_4481,
    allocator<ParamGeneratorInterface<FlagAndName>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_582a_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<FlagAndName>,
    shared_ptr_7843___shared_ptr_default_delete_4481,
    allocator<ParamGeneratorInterface<FlagAndName>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_b5dd = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<u8>,
    shared_ptr_e3c4___shared_ptr_default_delete_242e,
    allocator<ParamGeneratorInterface<u8>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_b5dd_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<u8>,
    shared_ptr_e3c4___shared_ptr_default_delete_242e,
    allocator<ParamGeneratorInterface<u8>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_11f5 = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<MachineType>,
    shared_ptr_c78c___shared_ptr_default_delete_73ab,
    allocator<ParamGeneratorInterface<MachineType>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_11f5_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<MachineType>,
    shared_ptr_c78c___shared_ptr_default_delete_73ab,
    allocator<ParamGeneratorInterface<MachineType>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_75da = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<MicrotaskQueueTestConfig>,
    shared_ptr_f8e3___shared_ptr_default_delete_2104,
    allocator<ParamGeneratorInterface<MicrotaskQueueTestConfig>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_75da_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<MicrotaskQueueTestConfig>,
    shared_ptr_f8e3___shared_ptr_default_delete_2104,
    allocator<ParamGeneratorInterface<MicrotaskQueueTestConfig>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_1716 = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<ElementAccess>,
    shared_ptr_de19___shared_ptr_default_delete_7034,
    allocator<ParamGeneratorInterface<ElementAccess>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_1716_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<ElementAccess>,
    shared_ptr_de19___shared_ptr_default_delete_7034,
    allocator<ParamGeneratorInterface<ElementAccess>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_ab88 = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<SharedOperator>,
    shared_ptr_4d50___shared_ptr_default_delete_c1ea,
    allocator<ParamGeneratorInterface<SharedOperator>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_ab88_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<SharedOperator>,
    shared_ptr_4d50___shared_ptr_default_delete_c1ea,
    allocator<ParamGeneratorInterface<SharedOperator>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_46fa = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>,
    shared_ptr_1b88___shared_ptr_default_delete_1ae4,
    allocator<ParamGeneratorInterface<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_46fa_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>,
    shared_ptr_1b88___shared_ptr_default_delete_1ae4,
    allocator<ParamGeneratorInterface<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_f97a = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<PureOperator>,
    shared_ptr_af90___shared_ptr_default_delete_e9f0,
    allocator<ParamGeneratorInterface<PureOperator>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_f97a_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<PureOperator>,
    shared_ptr_af90___shared_ptr_default_delete_e9f0,
    allocator<ParamGeneratorInterface<PureOperator>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_85f1 = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<BinaryOperation>,
    shared_ptr_93ed___shared_ptr_default_delete_09ab,
    allocator<ParamGeneratorInterface<BinaryOperation>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_85f1_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<BinaryOperation>,
    shared_ptr_93ed___shared_ptr_default_delete_09ab,
    allocator<ParamGeneratorInterface<BinaryOperation>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_0733 = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<LoadWithToInt64Extension>,
    shared_ptr_c147___shared_ptr_default_delete_7fb2,
    allocator<ParamGeneratorInterface<LoadWithToInt64Extension>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_0733_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<LoadWithToInt64Extension>,
    shared_ptr_c147___shared_ptr_default_delete_7fb2,
    allocator<ParamGeneratorInterface<LoadWithToInt64Extension>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_1351 = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<MachInst2>,
    shared_ptr_acf5___shared_ptr_default_delete_1910,
    allocator<ParamGeneratorInterface<MachInst2>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_1351_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<MachInst2>,
    shared_ptr_acf5___shared_ptr_default_delete_1910,
    allocator<ParamGeneratorInterface<MachInst2>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_39f7 = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<MemoryAccess>,
    shared_ptr_aacc___shared_ptr_default_delete_8c1a,
    allocator<ParamGeneratorInterface<MemoryAccess>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_39f7_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<MemoryAccess>,
    shared_ptr_aacc___shared_ptr_default_delete_8c1a,
    allocator<ParamGeneratorInterface<MemoryAccess>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_5d3c = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<AddOrSub128>,
    shared_ptr_6082___shared_ptr_default_delete_b187,
    allocator<ParamGeneratorInterface<AddOrSub128>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_5d3c_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<AddOrSub128>,
    shared_ptr_6082___shared_ptr_default_delete_b187,
    allocator<ParamGeneratorInterface<AddOrSub128>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_eb79 = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<ArchShuffle>,
    shared_ptr_7204___shared_ptr_default_delete_017e,
    allocator<ParamGeneratorInterface<ArchShuffle>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_eb79_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<ArchShuffle>,
    shared_ptr_7204___shared_ptr_default_delete_017e,
    allocator<ParamGeneratorInterface<ArchShuffle>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_a014 = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<BoundedLoop>,
    shared_ptr_5cdb___shared_ptr_default_delete_589e,
    allocator<ParamGeneratorInterface<BoundedLoop>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_a014_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<BoundedLoop>,
    shared_ptr_5cdb___shared_ptr_default_delete_589e,
    allocator<ParamGeneratorInterface<BoundedLoop>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_83f6 = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<BoundedPartialLoop>,
    shared_ptr_0fa3___shared_ptr_default_delete_4d07,
    allocator<ParamGeneratorInterface<BoundedPartialLoop>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_83f6_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<BoundedPartialLoop>,
    shared_ptr_0fa3___shared_ptr_default_delete_4d07,
    allocator<ParamGeneratorInterface<BoundedPartialLoop>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_b49a = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<OverflowBinopOp>,
    shared_ptr_d655___shared_ptr_default_delete_0d4d,
    allocator<ParamGeneratorInterface<OverflowBinopOp>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_b49a_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<OverflowBinopOp>,
    shared_ptr_d655___shared_ptr_default_delete_0d4d,
    allocator<ParamGeneratorInterface<OverflowBinopOp>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_6bd7 = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<ShuffleWithZeroInput>,
    shared_ptr_ccf1___shared_ptr_default_delete_d73a,
    allocator<ParamGeneratorInterface<ShuffleWithZeroInput>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_6bd7_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<ShuffleWithZeroInput>,
    shared_ptr_ccf1___shared_ptr_default_delete_d73a,
    allocator<ParamGeneratorInterface<ShuffleWithZeroInput>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_0c07 = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<SwizzleConstants>,
    shared_ptr_5efa___shared_ptr_default_delete_4919,
    allocator<ParamGeneratorInterface<SwizzleConstants>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_0c07_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<SwizzleConstants>,
    shared_ptr_5efa___shared_ptr_default_delete_4919,
    allocator<ParamGeneratorInterface<SwizzleConstants>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_311e = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<TestCaseData>,
    shared_ptr_3c02___shared_ptr_default_delete_e22c,
    allocator<ParamGeneratorInterface<TestCaseData>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_311e_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<TestCaseData>,
    shared_ptr_3c02___shared_ptr_default_delete_e22c,
    allocator<ParamGeneratorInterface<TestCaseData>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_7e9c = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<CompileType>,
    shared_ptr_07b1___shared_ptr_default_delete_676d,
    allocator<ParamGeneratorInterface<CompileType>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_7e9c_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<CompileType>,
    shared_ptr_07b1___shared_ptr_default_delete_676d,
    allocator<ParamGeneratorInterface<CompileType>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_a96f = __shared_ptr_pointer<
    *mut ParamGeneratorInterface<ValueType>,
    shared_ptr_d886___shared_ptr_default_delete_f40d,
    allocator<ParamGeneratorInterface<ValueType>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_a96f_vtable = __shared_ptr_pointer_vtable<
    *mut ParamGeneratorInterface<ValueType>,
    shared_ptr_d886___shared_ptr_default_delete_f40d,
    allocator<ParamGeneratorInterface<ValueType>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_49c9 = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<RandomNumberGeneratorTest, i32>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_96873,
    __Cr_allocator_TestInfo_2a370,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_49c9_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<RandomNumberGeneratorTest, i32>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_96873,
    __Cr_allocator_TestInfo_2a370,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_92c2 = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_e134b,
    __Cr_allocator_TestInfo_02f6d,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_92c2_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_e134b,
    __Cr_allocator_TestInfo_02f6d,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_90b2 = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<ExperimentalFlagImplicationTest, FlagAndName>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_e4145,
    __Cr_allocator_TestInfo_8421e,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_90b2_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<ExperimentalFlagImplicationTest, FlagAndName>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_e4145,
    __Cr_allocator_TestInfo_8421e,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_82e9 = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_aa9da,
    __Cr_allocator_TestInfo_5a27d,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_82e9_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_aa9da,
    __Cr_allocator_TestInfo_5a27d,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_a2ec = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<SlotConstraintTest, tuple_ParameterType_i32>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_b65e2,
    __Cr_allocator_TestInfo_f7635,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_a2ec_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<SlotConstraintTest, tuple_ParameterType_i32>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_b65e2,
    __Cr_allocator_TestInfo_f7635,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_ac00 = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<CommonSharedOperatorTest, SharedOperator>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_d7025,
    __Cr_allocator_TestInfo_e8c84,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_ac00_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<CommonSharedOperatorTest, SharedOperator>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_d7025,
    __Cr_allocator_TestInfo_e8c84,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_ba8d = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<
        JSSharedOperatorTest,
        crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    >,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_6b545,
    __Cr_allocator_TestInfo_c1c24,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_ba8d_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<
        JSSharedOperatorTest,
        crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    >,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_6b545,
    __Cr_allocator_TestInfo_c1c24,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_cae9 = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<MachineLoadOperatorTest, tuple_ce01>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_750f3,
    __Cr_allocator_TestInfo_03725,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_cae9_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<MachineLoadOperatorTest, tuple_ce01>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_750f3,
    __Cr_allocator_TestInfo_03725,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_eab1 = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<MachineStoreOperatorTest, tuple_d5eb>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_24a3d,
    __Cr_allocator_TestInfo_2e4cc,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_eab1_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<MachineStoreOperatorTest, tuple_d5eb>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_24a3d,
    __Cr_allocator_TestInfo_2e4cc,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_637c = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_78af4,
    __Cr_allocator_TestInfo_68337,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_637c_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_78af4,
    __Cr_allocator_TestInfo_68337,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_9bae = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<SimplifiedPureOperatorTest, PureOperator>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_bf008,
    __Cr_allocator_TestInfo_ca397,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_9bae_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<SimplifiedPureOperatorTest, PureOperator>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_bf008,
    __Cr_allocator_TestInfo_ca397,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_f89a = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_a6d38,
    __Cr_allocator_TestInfo_ef386,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_f89a_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_a6d38,
    __Cr_allocator_TestInfo_ef386,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_21db = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_c42b1,
    __Cr_allocator_TestInfo_03bda,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_21db_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_c42b1,
    __Cr_allocator_TestInfo_03bda,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_dccc = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorTestWithParam_MachineType, MachineType>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_7f135,
    __Cr_allocator_TestInfo_a1017,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_dccc_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorTestWithParam_MachineType, MachineType>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_7f135,
    __Cr_allocator_TestInfo_a1017,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_f0fb = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_a2b99,
    __Cr_allocator_TestInfo_4c84b,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_f0fb_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_a2b99,
    __Cr_allocator_TestInfo_4c84b,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_a0ef = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<
        TurboshaftInstructionSelectorChangeInt32ToInt64Test,
        LoadWithToInt64Extension,
    >,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_8b173,
    __Cr_allocator_TestInfo_7b14f,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_a0ef_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<
        TurboshaftInstructionSelectorChangeInt32ToInt64Test,
        LoadWithToInt64Extension,
    >,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_8b173,
    __Cr_allocator_TestInfo_7b14f,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_6daa = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_49362,
    __Cr_allocator_TestInfo_6ec58,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_6daa_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_49362,
    __Cr_allocator_TestInfo_6ec58,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_bd47 = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_88d1a,
    __Cr_allocator_TestInfo_f2e39,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_bd47_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_88d1a,
    __Cr_allocator_TestInfo_f2e39,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_8405 = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_fd2e5,
    __Cr_allocator_TestInfo_a8881,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_8405_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_fd2e5,
    __Cr_allocator_TestInfo_a8881,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_4a59 = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_77e96,
    __Cr_allocator_TestInfo_08381,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_4a59_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_77e96,
    __Cr_allocator_TestInfo_08381,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_4cf0 = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_4ad1f,
    __Cr_allocator_TestInfo_e2b66,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_4cf0_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_4ad1f,
    __Cr_allocator_TestInfo_e2b66,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_1177 = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<
        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
        ShuffleWithZeroInput,
    >,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_67a2c,
    __Cr_allocator_TestInfo_29417,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_1177_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<
        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
        ShuffleWithZeroInput,
    >,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_67a2c,
    __Cr_allocator_TestInfo_29417,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_b0f5 = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_b450b,
    __Cr_allocator_TestInfo_852db,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_b0f5_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_b450b,
    __Cr_allocator_TestInfo_852db,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_db9a = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<BytecodeGeneratorTest, path>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_ea1cc,
    __Cr_allocator_TestInfo_1baa7,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_db9a_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<BytecodeGeneratorTest, path>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_ea1cc,
    __Cr_allocator_TestInfo_1baa7,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_650d = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<SourcePositionTest, tuple_i32_TestCaseData>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_61f1b,
    __Cr_allocator_TestInfo_16fe0,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_650d_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<SourcePositionTest, tuple_i32_TestCaseData>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_61f1b,
    __Cr_allocator_TestInfo_16fe0,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_d24f = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicInvalid, tuple_ValueType_bool_SharedFlag>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_c831c,
    __Cr_allocator_TestInfo_aa4be,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_d24f_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicInvalid, tuple_ValueType_bool_SharedFlag>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_c831c,
    __Cr_allocator_TestInfo_aa4be,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_e1ca = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicInvalidPacked, tuple_ValueType_SharedFlag>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_7e7b7,
    __Cr_allocator_TestInfo_48c29,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_e1ca_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicInvalidPacked, tuple_ValueType_SharedFlag>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_7e7b7,
    __Cr_allocator_TestInfo_48c29,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_2235 = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicRMWInvalid, tuple_ValueType_bool_SharedFlag>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_811fe,
    __Cr_allocator_TestInfo_57a7f,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_2235_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicRMWInvalid, tuple_ValueType_bool_SharedFlag>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_811fe,
    __Cr_allocator_TestInfo_57a7f,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_6bc2 = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_32128,
    __Cr_allocator_TestInfo_2bc8e,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_6bc2_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_32128,
    __Cr_allocator_TestInfo_2bc8e,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_fcda = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestTable64, AddressType>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_aa880,
    __Cr_allocator_TestInfo_2769f,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_fcda_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestTable64, AddressType>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_aa880,
    __Cr_allocator_TestInfo_2769f,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_7f04 = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<ParameterizedMemoryProtectionTestWithSignalHandling, tuple_bool_bool>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_5ca78,
    __Cr_allocator_TestInfo_d9e41,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_7f04_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<ParameterizedMemoryProtectionTestWithSignalHandling, tuple_bool_bool>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_5ca78,
    __Cr_allocator_TestInfo_d9e41,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_3cc0 = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<TrapHandlerTest, TrapHandlerStyle>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_9cd22,
    __Cr_allocator_TestInfo_3aea8,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_3cc0_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<TrapHandlerTest, TrapHandlerStyle>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_9cd22,
    __Cr_allocator_TestInfo_3aea8,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_c025 = __shared_ptr_pointer<
    *mut ParameterizedTestSuiteInfo_TestInfo<WasmUseCounterTest, CompileType>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_abad6,
    __Cr_allocator_TestInfo_69acc,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_TestInfo_ptr_c025_vtable = __shared_ptr_pointer_vtable<
    *mut ParameterizedTestSuiteInfo_TestInfo<WasmUseCounterTest, CompileType>,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_abad6,
    __Cr_allocator_TestInfo_69acc,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_State_ptr_8c82 = __shared_ptr_pointer<
    *mut ReturnAction_Impl_State<i32, usize>,
    shared_ptr_State___shared_ptr_default_delete_State_State,
    allocator_State,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_State_ptr_8c82_vtable = __shared_ptr_pointer_vtable<
    *mut ReturnAction_Impl_State<i32, usize>,
    shared_ptr_State___shared_ptr_default_delete_State_State,
    allocator_State,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_State_ptr_c821 = __shared_ptr_pointer<
    *mut ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
    shared_ptr___shared_ptr_default_delete<
        ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
        ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
    >,
    allocator<ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_State_ptr_c821_vtable = __shared_ptr_pointer_vtable<
    *mut ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
    shared_ptr___shared_ptr_default_delete<
        ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
        ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
    >,
    allocator<ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_State_ptr_272e = __shared_ptr_pointer<
    *mut ReturnAction_Maybe_u32_Impl_Maybe_u32_State,
    shared_ptr___shared_ptr_default_delete<
        ReturnAction_Maybe_u32_Impl_Maybe_u32_State,
        ReturnAction_Maybe_u32_Impl_Maybe_u32_State,
    >,
    allocator<ReturnAction_Maybe_u32_Impl_Maybe_u32_State>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_State_ptr_272e_vtable = __shared_ptr_pointer_vtable<
    *mut ReturnAction_Maybe_u32_Impl_Maybe_u32_State,
    shared_ptr___shared_ptr_default_delete<
        ReturnAction_Maybe_u32_Impl_Maybe_u32_State,
        ReturnAction_Maybe_u32_Impl_Maybe_u32_State,
    >,
    allocator<ReturnAction_Maybe_u32_Impl_Maybe_u32_State>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_f2a8 = __shared_ptr_pointer<
    *mut internal_TypedExpectation_fn_0a38c,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_0a38c>,
    allocator<internal_TypedExpectation_fn_0a38c>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_f2a8_vtable = __shared_ptr_pointer_vtable<
    *mut internal_TypedExpectation_fn_0a38c,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_0a38c>,
    allocator<internal_TypedExpectation_fn_0a38c>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_5eb3 = __shared_ptr_pointer<
    *mut internal_TypedExpectation_fn_4ad7a,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_4ad7a>,
    allocator<internal_TypedExpectation_fn_4ad7a>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_5eb3_vtable = __shared_ptr_pointer_vtable<
    *mut internal_TypedExpectation_fn_4ad7a,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_4ad7a>,
    allocator<internal_TypedExpectation_fn_4ad7a>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_ddd8 = __shared_ptr_pointer<
    *mut internal_TypedExpectation_fn_40b6e,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_40b6e>,
    allocator<internal_TypedExpectation_fn_40b6e>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_ddd8_vtable = __shared_ptr_pointer_vtable<
    *mut internal_TypedExpectation_fn_40b6e,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_40b6e>,
    allocator<internal_TypedExpectation_fn_40b6e>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_848e = __shared_ptr_pointer<
    *mut internal_TypedExpectation_fn_bd0b6,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_bd0b6>,
    allocator<internal_TypedExpectation_fn_bd0b6>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_848e_vtable = __shared_ptr_pointer_vtable<
    *mut internal_TypedExpectation_fn_bd0b6,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_bd0b6>,
    allocator<internal_TypedExpectation_fn_bd0b6>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_b9f4 = __shared_ptr_pointer<
    *mut internal_TypedExpectation_fn_e88a1,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_e88a1>,
    allocator<internal_TypedExpectation_fn_e88a1>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_b9f4_vtable = __shared_ptr_pointer_vtable<
    *mut internal_TypedExpectation_fn_e88a1,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_e88a1>,
    allocator<internal_TypedExpectation_fn_e88a1>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_621a = __shared_ptr_pointer<
    *mut internal_TypedExpectation_fn_51e9f,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_51e9f>,
    allocator<internal_TypedExpectation_fn_51e9f>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_621a_vtable = __shared_ptr_pointer_vtable<
    *mut internal_TypedExpectation_fn_51e9f,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_51e9f>,
    allocator<internal_TypedExpectation_fn_51e9f>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_11b2 = __shared_ptr_pointer<
    *mut internal_TypedExpectation_fn_e2b09,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_e2b09>,
    allocator<internal_TypedExpectation_fn_e2b09>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_11b2_vtable = __shared_ptr_pointer_vtable<
    *mut internal_TypedExpectation_fn_e2b09,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_e2b09>,
    allocator<internal_TypedExpectation_fn_e2b09>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_1927 = __shared_ptr_pointer<
    *mut internal_TypedExpectation_fn_f1f5f,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_f1f5f>,
    allocator<internal_TypedExpectation_fn_f1f5f>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_1927_vtable = __shared_ptr_pointer_vtable<
    *mut internal_TypedExpectation_fn_f1f5f,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_f1f5f>,
    allocator<internal_TypedExpectation_fn_f1f5f>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_209e = __shared_ptr_pointer<
    *mut internal_TypedExpectation_fn_a107c,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_a107c>,
    allocator<internal_TypedExpectation_fn_a107c>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_209e_vtable = __shared_ptr_pointer_vtable<
    *mut internal_TypedExpectation_fn_a107c,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_a107c>,
    allocator<internal_TypedExpectation_fn_a107c>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_5204 = __shared_ptr_pointer<
    *mut internal_TypedExpectation_fn_93854,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_93854>,
    allocator<internal_TypedExpectation_fn_93854>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_5204_vtable = __shared_ptr_pointer_vtable<
    *mut internal_TypedExpectation_fn_93854,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_93854>,
    allocator<internal_TypedExpectation_fn_93854>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_71f7 = __shared_ptr_pointer<
    *mut internal_TypedExpectation_fn_288ca,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_288ca>,
    allocator<internal_TypedExpectation_fn_288ca>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_71f7_vtable = __shared_ptr_pointer_vtable<
    *mut internal_TypedExpectation_fn_288ca,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_288ca>,
    allocator<internal_TypedExpectation_fn_288ca>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_e97a = __shared_ptr_pointer<
    *mut internal_TypedExpectation_fn_94e9d,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_94e9d>,
    allocator<internal_TypedExpectation_fn_94e9d>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_e97a_vtable = __shared_ptr_pointer_vtable<
    *mut internal_TypedExpectation_fn_94e9d,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_94e9d>,
    allocator<internal_TypedExpectation_fn_94e9d>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_ef66 = __shared_ptr_pointer<
    *mut internal_TypedExpectation_fn_466db,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_466db>,
    allocator<internal_TypedExpectation_fn_466db>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_ef66_vtable = __shared_ptr_pointer_vtable<
    *mut internal_TypedExpectation_fn_466db,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_466db>,
    allocator<internal_TypedExpectation_fn_466db>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_e423 = __shared_ptr_pointer<
    *mut internal_TypedExpectation_fn_d81f1,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_d81f1>,
    allocator<internal_TypedExpectation_fn_d81f1>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_e423_vtable = __shared_ptr_pointer_vtable<
    *mut internal_TypedExpectation_fn_d81f1,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_d81f1>,
    allocator<internal_TypedExpectation_fn_d81f1>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_52b6 = __shared_ptr_pointer<
    *mut internal_TypedExpectation_fn_2d598,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_2d598>,
    allocator<internal_TypedExpectation_fn_2d598>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_52b6_vtable = __shared_ptr_pointer_vtable<
    *mut internal_TypedExpectation_fn_2d598,
    shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_2d598>,
    allocator<internal_TypedExpectation_fn_2d598>,
>;

#[cfg(feature = "cctest")]
pub type __shared_ptr_pointer_BackingStore_ptr_55d8 =
    __shared_ptr_pointer<*mut BackingStore, __Cr_default_delete_b7b17<BackingStore>, allocator<BackingStore>>;

#[cfg(feature = "cctest")]
pub type __shared_ptr_pointer_BackingStore_ptr_55d8_vtable =
    __shared_ptr_pointer_vtable<*mut BackingStore, __Cr_default_delete_b7b17<BackingStore>, allocator<BackingStore>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_Maybe_u32_ptr_bf42 = __shared_ptr_pointer<
    *mut Maybe<u32>,
    shared_ptr_Maybe_u32___shared_ptr_default_delete_Maybe_u32_Maybe_u32,
    allocator<Maybe<u32>>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_Maybe_u32_ptr_bf42_vtable = __shared_ptr_pointer_vtable<
    *mut Maybe<u32>,
    shared_ptr_Maybe_u32___shared_ptr_default_delete_Maybe_u32_Maybe_u32,
    allocator<Maybe<u32>>,
>;

pub type __shared_ptr_pointer_91e1 = __shared_ptr_pointer<
    *mut VirtualAddressSpacePageAllocator,
    __Cr_default_delete_b7b17<VirtualAddressSpacePageAllocator>,
    allocator<VirtualAddressSpacePageAllocator>,
>;

pub type __shared_ptr_pointer_91e1_vtable = __shared_ptr_pointer_vtable<
    *mut VirtualAddressSpacePageAllocator,
    __Cr_default_delete_b7b17<VirtualAddressSpacePageAllocator>,
    allocator<VirtualAddressSpacePageAllocator>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_3e14 = __shared_ptr_pointer<
    *mut AsyncCompilationResolver,
    shared_ptr___shared_ptr_default_delete<CompilationResultResolver, AsyncCompilationResolver>,
    allocator<AsyncCompilationResolver>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_3e14_vtable = __shared_ptr_pointer_vtable<
    *mut AsyncCompilationResolver,
    shared_ptr___shared_ptr_default_delete<CompilationResultResolver, AsyncCompilationResolver>,
    allocator<AsyncCompilationResolver>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_BackingStore_ptr_3c1f = __shared_ptr_pointer<
    *mut crate::src::objects::backing_store::BackingStore,
    __Cr_default_delete_b7b17<crate::src::objects::backing_store::BackingStore>,
    allocator<crate::src::objects::backing_store::BackingStore>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_BackingStore_ptr_3c1f_vtable = __shared_ptr_pointer_vtable<
    *mut crate::src::objects::backing_store::BackingStore,
    __Cr_default_delete_b7b17<crate::src::objects::backing_store::BackingStore>,
    allocator<crate::src::objects::backing_store::BackingStore>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_099a = __shared_ptr_pointer<
    *mut CompilationStatistics,
    shared_ptr___shared_ptr_default_delete<CompilationStatistics, CompilationStatistics>,
    allocator<CompilationStatistics>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_099a_vtable = __shared_ptr_pointer_vtable<
    *mut CompilationStatistics,
    shared_ptr___shared_ptr_default_delete<CompilationStatistics, CompilationStatistics>,
    allocator<CompilationStatistics>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_Coverage_ptr_c6c3 =
    __shared_ptr_pointer<*mut Coverage, __Cr_default_delete_b7b17<Coverage>, allocator<Coverage>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_Coverage_ptr_c6c3_vtable =
    __shared_ptr_pointer_vtable<*mut Coverage, __Cr_default_delete_b7b17<Coverage>, allocator<Coverage>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_f6b5 = __shared_ptr_pointer<
    *mut DisplayNamesInternal,
    shared_ptr___shared_ptr_default_delete<DisplayNamesInternal, DisplayNamesInternal>,
    allocator<DisplayNamesInternal>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_f6b5_vtable = __shared_ptr_pointer_vtable<
    *mut DisplayNamesInternal,
    shared_ptr___shared_ptr_default_delete<DisplayNamesInternal, DisplayNamesInternal>,
    allocator<DisplayNamesInternal>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_ac3c = __shared_ptr_pointer<
    *mut PluralRulesInternal,
    __Cr_default_delete_b7b17<PluralRulesInternal>,
    allocator<PluralRulesInternal>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_ac3c_vtable = __shared_ptr_pointer_vtable<
    *mut PluralRulesInternal,
    __Cr_default_delete_b7b17<PluralRulesInternal>,
    allocator<PluralRulesInternal>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_JSHeapBroker_ptr_856b = __shared_ptr_pointer<
    *mut JSHeapBroker,
    shared_ptr___shared_ptr_default_delete<JSHeapBroker, JSHeapBroker>,
    allocator<JSHeapBroker>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_JSHeapBroker_ptr_856b_vtable = __shared_ptr_pointer_vtable<
    *mut JSHeapBroker,
    shared_ptr___shared_ptr_default_delete<JSHeapBroker, JSHeapBroker>,
    allocator<JSHeapBroker>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_Reduction_ptr_d69c = __shared_ptr_pointer<
    *mut Reduction,
    shared_ptr___shared_ptr_default_delete<Reduction, Reduction>,
    allocator<Reduction>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_Reduction_ptr_d69c_vtable = __shared_ptr_pointer_vtable<
    *mut Reduction,
    shared_ptr___shared_ptr_default_delete<Reduction, Reduction>,
    allocator<Reduction>,
>;

#[cfg(feature = "cctest")]
pub type __shared_ptr_pointer_20c1 = __shared_ptr_pointer<
    *mut crate::test_::cctest::heap::heap_utils::MockTaskRunner,
    shared_ptr___shared_ptr_default_delete<
        crate::test_::cctest::heap::heap_utils::MockTaskRunner,
        crate::test_::cctest::heap::heap_utils::MockTaskRunner,
    >,
    allocator<crate::test_::cctest::heap::heap_utils::MockTaskRunner>,
>;

#[cfg(feature = "cctest")]
pub type __shared_ptr_pointer_20c1_vtable = __shared_ptr_pointer_vtable<
    *mut crate::test_::cctest::heap::heap_utils::MockTaskRunner,
    shared_ptr___shared_ptr_default_delete<
        crate::test_::cctest::heap::heap_utils::MockTaskRunner,
        crate::test_::cctest::heap::heap_utils::MockTaskRunner,
    >,
    allocator<crate::test_::cctest::heap::heap_utils::MockTaskRunner>,
>;

#[cfg(feature = "cctest")]
pub type __shared_ptr_pointer_e4e3 = __shared_ptr_pointer<
    *mut MockPlatform_MockTaskRunner,
    shared_ptr___shared_ptr_default_delete<MockPlatform_MockTaskRunner, MockPlatform_MockTaskRunner>,
    allocator<MockPlatform_MockTaskRunner>,
>;

#[cfg(feature = "cctest")]
pub type __shared_ptr_pointer_e4e3_vtable = __shared_ptr_pointer_vtable<
    *mut MockPlatform_MockTaskRunner,
    shared_ptr___shared_ptr_default_delete<MockPlatform_MockTaskRunner, MockPlatform_MockTaskRunner>,
    allocator<MockPlatform_MockTaskRunner>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_FastApiData_ptr_b585 = __shared_ptr_pointer<
    *mut FastApiData,
    shared_ptr_FastApiData_array___shared_ptr_default_delete_FastApiData_array_FastApiData,
    allocator<FastApiData>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_FastApiData_ptr_b585_vtable = __shared_ptr_pointer_vtable<
    *mut FastApiData,
    shared_ptr_FastApiData_array___shared_ptr_default_delete_FastApiData_array_FastApiData,
    allocator<FastApiData>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_NativeModule_ptr_a4b4 = __shared_ptr_pointer<
    *mut NativeModule,
    shared_ptr___shared_ptr_default_delete<NativeModule, NativeModule>,
    allocator<NativeModule>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_NativeModule_ptr_a4b4_vtable = __shared_ptr_pointer_vtable<
    *mut NativeModule,
    shared_ptr___shared_ptr_default_delete<NativeModule, NativeModule>,
    allocator<NativeModule>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_5c71 = __shared_ptr_pointer<
    *mut StreamingDecoder,
    __Cr_default_delete_b7b17<StreamingDecoder>,
    allocator<StreamingDecoder>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_5c71_vtable = __shared_ptr_pointer_vtable<
    *mut StreamingDecoder,
    __Cr_default_delete_b7b17<StreamingDecoder>,
    allocator<StreamingDecoder>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_WasmModule_ptr_0e93 = __shared_ptr_pointer<
    *mut WasmModule,
    shared_ptr___shared_ptr_default_delete<WasmModule, WasmModule>,
    allocator<WasmModule>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_WasmModule_ptr_0e93_vtable = __shared_ptr_pointer_vtable<
    *mut WasmModule,
    shared_ptr___shared_ptr_default_delete<WasmModule, WasmModule>,
    allocator<WasmModule>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_83c7 = __shared_ptr_pointer<
    *mut MockCompilationResolver,
    __Cr_default_delete_b7b17<MockCompilationResolver>,
    allocator<MockCompilationResolver>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_pointer_83c7_vtable = __shared_ptr_pointer_vtable<
    *mut MockCompilationResolver,
    __Cr_default_delete_b7b17<MockCompilationResolver>,
    allocator<MockCompilationResolver>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_32eb = __shared_ptr_pointer<
    *mut EvaluateCallbackWrapper<Backend_AwaitPromiseCallback>,
    shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_cee9,
    allocator<EvaluateCallbackWrapper<Backend_AwaitPromiseCallback>>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_32eb_vtable = __shared_ptr_pointer_vtable<
    *mut EvaluateCallbackWrapper<Backend_AwaitPromiseCallback>,
    shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_cee9,
    allocator<EvaluateCallbackWrapper<Backend_AwaitPromiseCallback>>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_3555 = __shared_ptr_pointer<
    *mut EvaluateCallbackWrapper<Backend_CallFunctionOnCallback>,
    shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_62d1,
    allocator<EvaluateCallbackWrapper<Backend_CallFunctionOnCallback>>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_3555_vtable = __shared_ptr_pointer_vtable<
    *mut EvaluateCallbackWrapper<Backend_CallFunctionOnCallback>,
    shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_62d1,
    allocator<EvaluateCallbackWrapper<Backend_CallFunctionOnCallback>>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_42e5 = __shared_ptr_pointer<
    *mut EvaluateCallbackWrapper<Backend_EvaluateCallback>,
    shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_f1cc,
    allocator<EvaluateCallbackWrapper<Backend_EvaluateCallback>>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_42e5_vtable = __shared_ptr_pointer_vtable<
    *mut EvaluateCallbackWrapper<Backend_EvaluateCallback>,
    shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_f1cc,
    allocator<EvaluateCallbackWrapper<Backend_EvaluateCallback>>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_001c = __shared_ptr_pointer<
    *mut EvaluateCallbackWrapper<Backend_RunScriptCallback>,
    shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_e890,
    allocator<EvaluateCallbackWrapper<Backend_RunScriptCallback>>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_001c_vtable = __shared_ptr_pointer_vtable<
    *mut EvaluateCallbackWrapper<Backend_RunScriptCallback>,
    shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_e890,
    allocator<EvaluateCallbackWrapper<Backend_RunScriptCallback>>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_c37f = __shared_ptr_pointer<
    *mut AsyncStackTrace,
    shared_ptr___shared_ptr_default_delete<AsyncStackTrace, AsyncStackTrace>,
    allocator<AsyncStackTrace>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_c37f_vtable = __shared_ptr_pointer_vtable<
    *mut AsyncStackTrace,
    shared_ptr___shared_ptr_default_delete<AsyncStackTrace, AsyncStackTrace>,
    allocator<AsyncStackTrace>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_ecfa = __shared_ptr_pointer<
    *mut InspectedContext,
    shared_ptr___shared_ptr_default_delete<InspectedContext, InspectedContext>,
    allocator<InspectedContext>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_ecfa_vtable = __shared_ptr_pointer_vtable<
    *mut InspectedContext,
    shared_ptr___shared_ptr_default_delete<InspectedContext, InspectedContext>,
    allocator<InspectedContext>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_7016 = __shared_ptr_pointer<
    *mut V8DebuggerScript,
    __Cr_default_delete_b7b17<V8DebuggerScript>,
    allocator<V8DebuggerScript>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_7016_vtable = __shared_ptr_pointer_vtable<
    *mut V8DebuggerScript,
    __Cr_default_delete_b7b17<V8DebuggerScript>,
    allocator<V8DebuggerScript>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_CancelToken_ptr_aa3d = __shared_ptr_pointer<
    *mut V8InspectorImpl_EvaluateScope_CancelToken,
    shared_ptr___shared_ptr_default_delete<
        V8InspectorImpl_EvaluateScope_CancelToken,
        V8InspectorImpl_EvaluateScope_CancelToken,
    >,
    allocator<V8InspectorImpl_EvaluateScope_CancelToken>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_CancelToken_ptr_aa3d_vtable = __shared_ptr_pointer_vtable<
    *mut V8InspectorImpl_EvaluateScope_CancelToken,
    shared_ptr___shared_ptr_default_delete<
        V8InspectorImpl_EvaluateScope_CancelToken,
        V8InspectorImpl_EvaluateScope_CancelToken,
    >,
    allocator<V8InspectorImpl_EvaluateScope_CancelToken>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_8da1 = __shared_ptr_pointer<
    *mut V8InspectorSessionImpl,
    shared_ptr___shared_ptr_default_delete<V8InspectorSessionImpl, V8InspectorSessionImpl>,
    allocator<V8InspectorSessionImpl>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_8da1_vtable = __shared_ptr_pointer_vtable<
    *mut V8InspectorSessionImpl,
    shared_ptr___shared_ptr_default_delete<V8InspectorSessionImpl, V8InspectorSessionImpl>,
    allocator<V8InspectorSessionImpl>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_d3b9 = __shared_ptr_pointer<
    *mut V8StackTraceImpl,
    __Cr_default_delete_b7b17<V8StackTraceImpl>,
    allocator<V8StackTraceImpl>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_pointer_d3b9_vtable = __shared_ptr_pointer_vtable<
    *mut V8StackTraceImpl,
    __Cr_default_delete_b7b17<V8StackTraceImpl>,
    allocator<V8StackTraceImpl>,
>;

impl<T: Copy, _Dp: Copy, U: Copy> __shared_ptr_pointer<*mut T, _Dp, allocator<U>> {
    #[inline]
    pub unsafe fn __Cr___on_zero_shared_8eb3d(this: *mut Self) {
        __Cr_default_delete_c09b7::<[T; 0]> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_const_88_8da8f((*this).__ptr_);
    }
}

impl<T: Copy, _Dp: Copy> __shared_ptr_pointer<*mut T, _Dp, allocator<T>> {
    #[inline]
    pub unsafe fn __Cr___on_zero_shared_a15dd(this: *mut Self) {
        __Cr_default_delete_b7b17::<T> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_const_08ced((*this).__ptr_);
    }
}

#[cfg(feature = "testing")]
impl<T: Copy>
    __shared_ptr_pointer<
        *mut ParamGeneratorInterface<T>,
        shared_ptr___shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
        allocator<ParamGeneratorInterface<T>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___on_zero_shared_d1379(this: *mut Self) {
        __Cr_default_delete_b7b17::<ParamGeneratorInterface<T>> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_const_3c3e9((*this).__ptr_);
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    __shared_ptr_pointer<
        *mut ParameterizedTestSuiteInfo_TestInfo<T, U>,
        shared_ptr___shared_ptr_default_delete<
            ParameterizedTestSuiteInfo_TestInfo<T, U>,
            ParameterizedTestSuiteInfo_TestInfo<T, U>,
        >,
        allocator<ParameterizedTestSuiteInfo_TestInfo<T, U>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___on_zero_shared_231b9<V: Copy>(this: *mut Self) {
        __Cr_default_delete_b7b17::<ParameterizedTestSuiteInfo_TestInfo<T, U>> {
            _empty: 0,
            _of: std::marker::PhantomData,
        }
        .call_TestInfo_ptr::<V>((*this).__ptr_);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    __shared_ptr_pointer<
        *mut TypedExpectation<T, U, Action<V>>,
        shared_ptr___shared_ptr_default_delete<ExpectationBase, TypedExpectation<T, U, Action<V>>>,
        allocator<TypedExpectation<T, U, Action<V>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr___on_zero_shared_8c3cb(this: *mut Self) {
        __Cr_default_delete_b7b17::<TypedExpectation<T, U, Action<V>>> { _empty: 0, _of: std::marker::PhantomData }
            .call_TypedExpectation_fn_ptr((*this).__ptr_);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __shared_ptr_pointer<
        *mut EvaluateCallbackWrapper<T>,
        shared_ptr___shared_ptr_default_delete<EvaluateCallback, EvaluateCallbackWrapper<T>>,
        allocator<EvaluateCallbackWrapper<T>>,
    >
{
    #[inline]
    pub unsafe fn __Cr___on_zero_shared_cb0f3(this: *mut Self) {
        __Cr_default_delete_b7b17::<EvaluateCallbackWrapper<T>> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_const_0dbf5((*this).__ptr_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace<_Tp, const N: usize> {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; N],
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_vtable<_Tp, T> {
    pub destroy: unsafe extern "C" fn(*mut T),
    pub delete: unsafe extern "C" fn(*mut T),
    pub __on_zero_shared: unsafe extern "C" fn(*mut T),
    pub __get_deleter: unsafe extern "C" fn(*const T, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut T),
    pub _of: std::marker::PhantomData<_Tp>,
}

#[cfg(feature = "cctest")]
pub type __shared_ptr_emplace_MetricsRecorder_fc58_vtable =
    __shared_ptr_emplace_vtable<MetricsRecorder, __shared_ptr_emplace<MetricsRecorder, 40>>;

impl<_Tp: Copy, const N: usize> __shared_ptr_emplace<_Tp, N> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }

    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut _Tp { &raw mut (*this).__buffer_ as *mut _Tp }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_4427f(this: *mut Self) {}

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_weak_336c3(this: *mut Self) {
        let mut tmp = allocator::<__shared_ptr_emplace<_Tp, N>>::new::<_Tp>(allocator::<_Tp> {
            _empty: 0,
            _of: std::marker::PhantomData,
        });
        allocator_traits::<allocator<__shared_ptr_emplace<_Tp, N>>>::__Cr_deallocate_T_T_usize_3a201(
            &raw mut tmp,
            pointer_traits::<*mut __shared_ptr_emplace<_Tp, N>>::pointer_to(this),
            1,
        );
    }
}

#[cfg(feature = "unittests")]
pub type __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_85b55 = __shared_ptr_emplace_vtable<
    DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
    __shared_ptr_emplace<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda, 8>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_1a8fe = __shared_ptr_emplace_vtable<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, __shared_ptr_emplace<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, 8>>;

#[cfg(feature = "unittests")]
pub type __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_1e6fe = __shared_ptr_emplace_vtable<
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293, 8>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_153ae = __shared_ptr_emplace_vtable<
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298, 8>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_e5b33 = __shared_ptr_emplace_vtable<
    ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        1,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_610e8 = __shared_ptr_emplace_vtable<
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335, 1>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_842e1 = __shared_ptr_emplace_vtable<
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343, 8>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_1a1e8 = __shared_ptr_emplace_vtable<
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349, 8>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_8716a = __shared_ptr_emplace_vtable<
    ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367, 1>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_bd3f6 = __shared_ptr_emplace_vtable<
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392, 1>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_c9b49 = __shared_ptr_emplace_vtable<
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400, 8>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_ee787 = __shared_ptr_emplace_vtable<
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406, 8>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_fa52d = __shared_ptr_emplace_vtable<
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    __shared_ptr_emplace<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        8,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_2aedd = __shared_ptr_emplace_vtable<
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    __shared_ptr_emplace<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        8,
    >,
>;

#[cfg(feature = "cctest")]
pub type __shared_ptr_emplace_e341_vtable =
    __shared_ptr_emplace_vtable<CustomInSandboxAllocator, __shared_ptr_emplace<CustomInSandboxAllocator, 24>>;

#[cfg(feature = "cctest")]
pub type __shared_ptr_emplace_DummyAllocator_319b_vtable =
    __shared_ptr_emplace_vtable<DummyAllocator, __shared_ptr_emplace<DummyAllocator, 24>>;

#[cfg(feature = "cctest")]
pub type __shared_ptr_emplace_NullptrAllocator_99a0_vtable =
    __shared_ptr_emplace_vtable<NullptrAllocator, __shared_ptr_emplace<NullptrAllocator, 8>>;

#[cfg(feature = "cctest")]
pub type __Cr___shared_ptr_emplace_Resolver_allocator_Resolver_vtable_60c23 = __shared_ptr_emplace_vtable<
    TestWasmAbortStreamingAfterContextDisposal_Resolver,
    __shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposal_Resolver, 8>,
>;

pub type __shared_ptr_emplace_bool_allocator_bool_vtable =
    __shared_ptr_emplace_vtable<bool, __shared_ptr_emplace<bool, 1>>;

#[cfg(feature = "samples")]
pub type __shared_ptr_emplace_DefaultPlatform_7fc4_vtable =
    __shared_ptr_emplace_vtable<DefaultPlatform, __shared_ptr_emplace<DefaultPlatform, 16>>;

#[cfg(feature = "tests")]
pub type __shared_ptr_emplace_TestPlatform_38ed_vtable =
    __shared_ptr_emplace_vtable<TestPlatform, __shared_ptr_emplace<TestPlatform, 24>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_dbc6_vtable =
    __shared_ptr_emplace_vtable<RelativeDateTimeFormatter, __shared_ptr_emplace<RelativeDateTimeFormatter, 88>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_d581_vtable =
    __shared_ptr_emplace_vtable<LocalizedNumberFormatter, __shared_ptr_emplace<LocalizedNumberFormatter, 312>>;

#[cfg(feature = "redline")]
pub type __shared_ptr_emplace_RarityState_a663_vtable =
    __shared_ptr_emplace_vtable<RarityState, __shared_ptr_emplace<RarityState, 288>>;

pub type __shared_ptr_emplace_string_allocator_string_vtable =
    __shared_ptr_emplace_vtable<string, __shared_ptr_emplace<string, 24>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_tuple_bool_bool_299d_vtable =
    __shared_ptr_emplace_vtable<tuple_bool_bool, __shared_ptr_emplace<tuple_bool_bool, 2>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_1b76_vtable =
    __shared_ptr_emplace_vtable<tuple_i32_TestCaseData, __shared_ptr_emplace<tuple_i32_TestCaseData, 32>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_b5db_vtable =
    __shared_ptr_emplace_vtable<tuple_d5eb, __shared_ptr_emplace<tuple_d5eb, 3>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_4d27_vtable =
    __shared_ptr_emplace_vtable<tuple_ce01, __shared_ptr_emplace<tuple_ce01, 3>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_8bbb_vtable =
    __shared_ptr_emplace_vtable<tuple_016c, __shared_ptr_emplace<tuple_016c, 2>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_f34a_vtable =
    __shared_ptr_emplace_vtable<tuple_ParameterType_i32, __shared_ptr_emplace<tuple_ParameterType_i32, 8>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_33cf_vtable = __shared_ptr_emplace_vtable<
    tuple_ValueType_bool_SharedFlag,
    __shared_ptr_emplace<tuple_ValueType_bool_SharedFlag, 8>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_9193_vtable =
    __shared_ptr_emplace_vtable<tuple_ValueType_SharedFlag, __shared_ptr_emplace<tuple_ValueType_SharedFlag, 8>>;

pub type __shared_ptr_emplace_vector_u8_allocator_vector_u8_vtable =
    __shared_ptr_emplace_vtable<vector_JsType, __shared_ptr_emplace<vector_JsType, 24>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_vector_Chunk_ad4f_vtable =
    __shared_ptr_emplace_vtable<__Cr_vector_Chunk_9d677, __shared_ptr_emplace<__Cr_vector_Chunk_9d677, 24>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_vector_Chunk_26cb_vtable =
    __shared_ptr_emplace_vtable<__Cr_vector_Chunk_a85c2, __shared_ptr_emplace<__Cr_vector_Chunk_a85c2, 24>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_vector_Chunk_fc5d_vtable =
    __shared_ptr_emplace_vtable<__Cr_vector_Chunk_72ce0, __shared_ptr_emplace<__Cr_vector_Chunk_72ce0, 24>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_vector_Chunk_bdc7_vtable =
    __shared_ptr_emplace_vtable<__Cr_vector_Chunk_c13ac, __shared_ptr_emplace<__Cr_vector_Chunk_c13ac, 24>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_OnceAction_fn_61c0_vtable =
    __shared_ptr_emplace_vtable<testing_OnceAction_fn_b5201, __shared_ptr_emplace<testing_OnceAction_fn_b5201, 32>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_OnceAction_fn_3e31 = __shared_ptr_emplace<OnceAction<__Cr_function_7c2b3<usize>>, 32>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_OnceAction_fn_3e31_vtable =
    __shared_ptr_emplace_vtable<OnceAction<__Cr_function_7c2b3<usize>>, __shared_ptr_emplace_OnceAction_fn_3e31>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_OnceAction_fn_6654 = __shared_ptr_emplace<OnceAction<__Cr_function_fn_ccfbc>, 32>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_OnceAction_fn_6654_vtable =
    __shared_ptr_emplace_vtable<OnceAction<__Cr_function_fn_ccfbc>, __shared_ptr_emplace_OnceAction_fn_6654>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_OnceAction_fn_e0c9 = __shared_ptr_emplace<OnceAction<__Cr_function_fn_1027a>, 32>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_OnceAction_fn_e0c9_vtable =
    __shared_ptr_emplace_vtable<OnceAction<__Cr_function_fn_1027a>, __shared_ptr_emplace_OnceAction_fn_e0c9>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_88de =
    __shared_ptr_emplace<OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>, 16>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_88de_vtable = __shared_ptr_emplace_vtable<
    OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>,
    __shared_ptr_emplace_88de,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_OnceAction_fn_1cdc = __shared_ptr_emplace<OnceAction<__Cr_function_fn_96194>, 32>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_OnceAction_fn_1cdc_vtable =
    __shared_ptr_emplace_vtable<OnceAction<__Cr_function_fn_96194>, __shared_ptr_emplace_OnceAction_fn_1cdc>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_OnceAction_fn_c866 = __shared_ptr_emplace<OnceAction<__Cr_function_fn_3eedd>, 32>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_OnceAction_fn_c866_vtable =
    __shared_ptr_emplace_vtable<OnceAction<__Cr_function_fn_3eedd>, __shared_ptr_emplace_OnceAction_fn_c866>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_OnceAction_fn_d780_vtable =
    __shared_ptr_emplace_vtable<testing_OnceAction_fn_a9deb, __shared_ptr_emplace<testing_OnceAction_fn_a9deb, 32>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_5a6a_vtable = __shared_ptr_emplace_vtable<
    OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
    __shared_ptr_emplace<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, 16>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_OnceAction_fn_1e17 = __shared_ptr_emplace<OnceAction<__Cr_function_fn_d0930>, 32>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_OnceAction_fn_1e17_vtable =
    __shared_ptr_emplace_vtable<OnceAction<__Cr_function_fn_d0930>, __shared_ptr_emplace_OnceAction_fn_1e17>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_OnceImpl_usize_97bf = __shared_ptr_emplace<ReturnAction_OnceImpl<i32, usize>, 16>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_OnceImpl_usize_97bf_vtable =
    __shared_ptr_emplace_vtable<ReturnAction_OnceImpl<i32, usize>, __shared_ptr_emplace_OnceImpl_usize_97bf>;

pub type __shared_ptr_emplace_usize_allocator_usize_vtable =
    __shared_ptr_emplace_vtable<usize, __shared_ptr_emplace<usize, 8>>;

#[cfg(feature = "shell")]
pub type __shared_ptr_emplace_53f5_vtable =
    __shared_ptr_emplace_vtable<ModuleEmbedderData, __shared_ptr_emplace<ModuleEmbedderData, 176>>;

#[cfg(feature = "shell")]
pub type __shared_ptr_emplace_AsyncHooksWrap_2d72_vtable =
    __shared_ptr_emplace_vtable<AsyncHooksWrap, __shared_ptr_emplace<AsyncHooksWrap, 48>>;

#[cfg(feature = "shell")]
pub type __shared_ptr_emplace_9352_vtable = __shared_ptr_emplace_vtable<
    DelayedTasksPlatform_DelayedTaskRunner,
    __shared_ptr_emplace<DelayedTasksPlatform_DelayedTaskRunner, 32>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_Global_Value_b758 = __shared_ptr_emplace<Global<Value>, 8>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_Global_Value_b758_vtable =
    __shared_ptr_emplace_vtable<Global<Value>, __shared_ptr_emplace_Global_Value_b758>;

#[cfg(feature = "v8")]
pub type __Cr___shared_ptr_emplace_Resolver_allocator_Resolver_vtable_3d23e = __shared_ptr_emplace_vtable<
    WasmModuleCompilation_Impl_Resolver,
    __shared_ptr_emplace<WasmModuleCompilation_Impl_Resolver, 40>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_WasmStreaming_68c6_vtable =
    __shared_ptr_emplace_vtable<WasmStreaming, __shared_ptr_emplace<WasmStreaming, 8>>;

#[cfg(feature = "shell")]
pub type __shared_ptr_emplace_Worker_allocator_Worker_vtable =
    __shared_ptr_emplace_vtable<Worker, __shared_ptr_emplace<Worker, 208>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_19cc = __shared_ptr_emplace<UniqueArray<u8, *const u8>, 16>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_19cc_vtable =
    __shared_ptr_emplace_vtable<UniqueArray<u8, *const u8>, __shared_ptr_emplace_19cc>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_8159_vtable =
    __shared_ptr_emplace_vtable<AsyncCompilationResolver, __shared_ptr_emplace<AsyncCompilationResolver, 40>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_c0e1_vtable = __shared_ptr_emplace_vtable<
    AsyncInstantiateCompileResultResolver,
    __shared_ptr_emplace<AsyncInstantiateCompileResultResolver, 48>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_35ca_vtable =
    __shared_ptr_emplace_vtable<CodeCacheForTesting, __shared_ptr_emplace<CodeCacheForTesting, 48>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_8f17_vtable =
    __shared_ptr_emplace_vtable<CppgcPlatformAdapter, __shared_ptr_emplace<CppgcPlatformAdapter, 40>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_00d4_vtable =
    __shared_ptr_emplace_vtable<DefaultInSandboxAllocator, __shared_ptr_emplace<DefaultInSandboxAllocator, 40>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_DeleteNative_c9db_vtable =
    __shared_ptr_emplace_vtable<DeleteNative, __shared_ptr_emplace<DeleteNative, 1>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_e102_vtable = __shared_ptr_emplace_vtable<
    MockPlatform_MockForegroundTaskRunner,
    __shared_ptr_emplace<MockPlatform_MockForegroundTaskRunner, 16>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_MockTaskRunner_f6a6_vtable = __shared_ptr_emplace_vtable<
    crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner,
    __shared_ptr_emplace<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner, 24>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_Counters_allocator_Counters_vtable =
    __shared_ptr_emplace_vtable<Counters, __shared_ptr_emplace<Counters, 8944>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_DeleteCounter_22f4_vtable =
    __shared_ptr_emplace_vtable<DeleteCounter, __shared_ptr_emplace<DeleteCounter, 8>>;

#[cfg(feature = "testing")]
pub type __shared_ptr_emplace_ddb2_vtable =
    __shared_ptr_emplace_vtable<FrontendChannelImpl, __shared_ptr_emplace<FrontendChannelImpl, 48>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_05e3_vtable =
    __shared_ptr_emplace_vtable<FutexManagedObjectWaitList, __shared_ptr_emplace<FutexManagedObjectWaitList, 16>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_0df9_vtable =
    __shared_ptr_emplace_vtable<IcuBreakIteratorWithText, __shared_ptr_emplace<IcuBreakIteratorWithText, 16>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_52b4_vtable =
    __shared_ptr_emplace_vtable<OperationsBarrier, __shared_ptr_emplace<OperationsBarrier, 32>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_3dd8_vtable =
    __shared_ptr_emplace_vtable<WasmDispatchTableData, __shared_ptr_emplace<WasmDispatchTableData, 40>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_2e6a_vtable =
    __shared_ptr_emplace_vtable<WithSharedManagedTag, __shared_ptr_emplace<WithSharedManagedTag, 4>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_vtable =
    __shared_ptr_emplace_vtable<OsrHelper, __shared_ptr_emplace<OsrHelper, 16>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_MockTaskRunner_605d_vtable = __shared_ptr_emplace_vtable<
    crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
    __shared_ptr_emplace<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner, 24>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_Recorder_allocator_Recorder_vtable =
    __shared_ptr_emplace_vtable<Recorder, __shared_ptr_emplace<Recorder, 104>>;

#[cfg(feature = "torque_base")]
pub type __shared_ptr_emplace_ca6a_vtable =
    __shared_ptr_emplace_vtable<LocationReference, __shared_ptr_emplace<LocationReference, 528>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_CompileResolver_b6fb_vtable =
    __shared_ptr_emplace_vtable<CompileResolver, __shared_ptr_emplace<CompileResolver, 40>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_MockTaskRunner_68a3_vtable = __shared_ptr_emplace_vtable<
    crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner,
    __shared_ptr_emplace<
        crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner,
        136,
    >,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_MockTaskRunner_a44e_vtable = __shared_ptr_emplace_vtable<
    crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner,
    __shared_ptr_emplace<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner, 64>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_3784_vtable =
    __shared_ptr_emplace_vtable<NativeModuleWireBytesStorage, __shared_ptr_emplace<NativeModuleWireBytesStorage, 24>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_TestResolver_86cc_vtable =
    __shared_ptr_emplace_vtable<TestResolver, __shared_ptr_emplace<TestResolver, 40>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_TestResolver_e693_vtable = __shared_ptr_emplace_vtable<
    crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver,
    __shared_ptr_emplace<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver, 32>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_EmptyResolver_1b3a_vtable =
    __shared_ptr_emplace_vtable<EmptyResolver, __shared_ptr_emplace<EmptyResolver, 8>>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_MetricsRecorder_be78_vtable = __shared_ptr_emplace_vtable<
    crate::test_::unittests::wasm::wasm_metrics_unittest::MetricsRecorder,
    __shared_ptr_emplace<crate::test_::unittests::wasm::wasm_metrics_unittest::MetricsRecorder, 80>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_SectionBuffer_f433_vtable = __shared_ptr_emplace_vtable<
    StreamingDecoder_SectionBuffer,
    __shared_ptr_emplace<StreamingDecoder_SectionBuffer, 40>,
>;

#[cfg(feature = "unittests")]
pub type __shared_ptr_emplace_TestResolver_8383_vtable = __shared_ptr_emplace_vtable<
    WasmCompileHelper_TestResolver,
    __shared_ptr_emplace<WasmCompileHelper_TestResolver, 16>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_WasmModule_allocator_WasmModule_vtable =
    __shared_ptr_emplace_vtable<WasmModule, __shared_ptr_emplace<WasmModule, 824>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_65ea_vtable =
    __shared_ptr_emplace_vtable<WasmModuleCoverageData, __shared_ptr_emplace<WasmModuleCoverageData, 24>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_9d0a_vtable =
    __shared_ptr_emplace_vtable<WasmWrapperHandle, __shared_ptr_emplace<WasmWrapperHandle, 16>>;

#[cfg(feature = "fuzzers")]
pub type __shared_ptr_emplace_f0f1_vtable =
    __shared_ptr_emplace_vtable<AsyncFuzzerResolver, __shared_ptr_emplace<AsyncFuzzerResolver, 32>>;

#[cfg(feature = "fuzzers")]
pub type __shared_ptr_emplace_TestResolver_7f9d_vtable = __shared_ptr_emplace_vtable<
    crate::test_::fuzzer::wasm::streaming::TestResolver,
    __shared_ptr_emplace<crate::test_::fuzzer::wasm::streaming::TestResolver, 64>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_ecb4_vtable =
    __shared_ptr_emplace_vtable<DefaultForegroundTaskRunner, __shared_ptr_emplace<DefaultForegroundTaskRunner, 184>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_DefaultJobState_f6ca_vtable =
    __shared_ptr_emplace_vtable<DefaultJobState, __shared_ptr_emplace<DefaultJobState, 104>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_2614_vtable = __shared_ptr_emplace_vtable<
    DefaultWorkerThreadsTaskRunner,
    __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner, 216>,
>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_InjectedScript_02af_vtable =
    __shared_ptr_emplace_vtable<InjectedScript, __shared_ptr_emplace<InjectedScript, 208>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_StackFrame_allocator_StackFrame_vtable =
    __shared_ptr_emplace_vtable<StackFrame, __shared_ptr_emplace<StackFrame, 88>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_6989_vtable =
    __shared_ptr_emplace_vtable<V8DebuggerBarrier, __shared_ptr_emplace<V8DebuggerBarrier, 16>>;

#[cfg(feature = "v8")]
pub type __shared_ptr_emplace_AsyncCallbacks_4194_vtable = __shared_ptr_emplace_vtable<
    V8HeapProfilerAgentImpl_AsyncCallbacks,
    __shared_ptr_emplace<V8HeapProfilerAgentImpl_AsyncCallbacks, 64>,
>;

#[cfg(feature = "testing")]
pub type __shared_ptr_emplace_FuncData_allocator_FuncData_vtable =
    __shared_ptr_emplace_vtable<FuncData, __shared_ptr_emplace<FuncData, 48>>;

#[cfg(feature = "testing")]
pub type __shared_ptr_emplace_ManagedData_b81a_vtable =
    __shared_ptr_emplace_vtable<ManagedData, __shared_ptr_emplace<ManagedData, 16>>;

impl __shared_ptr_emplace<string, 24> {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn ctor_allocator_string_i8_array_ref_136<const N: usize>(
        this: *mut Self,
        __a: allocator<string>,
        __args: *const [i8; N],
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_string_allocator_string_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<string>>::construct_allocator_string_ref_string_ptr_i8_array_ref_36::<N>(
            allocator::<string> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

#[cfg(feature = "v8")]
impl __shared_ptr_emplace<WasmWrapperHandle, 16> {
    #[inline]
    pub unsafe fn ctor_allocator_WasmWrapperHandle(
        this: *mut Self,
        __a: allocator<WasmWrapperHandle>,
        __args: usize,
        __args_3: usize,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_9d0a_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<WasmWrapperHandle>>::construct_allocator_WasmWrapperHandle_ref(
            allocator::<WasmWrapperHandle> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

#[cfg(feature = "v8")]
impl __shared_ptr_emplace<DefaultJobState, 104> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_allocator_DefaultJobState_DefaultPlatform_ptr_r_f7c21<T: Copy>(
        this: *mut Self,
        __a: allocator<DefaultJobState>,
        __args: *mut crate::src::libplatform::default_platform::DefaultPlatform,
        __args_3: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        __args_4: *mut TaskPriority,
        __args_5: *const usize,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<DefaultJobState>>::__Cr_construct_allocator_DefaultJobState_ref_DefaultJobState_p_2158d::<T>(allocator::<DefaultJobState> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args, __args_3, __args_4, __args_5);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_allocator_DefaultJobState_DefaultPlatform_ptr_r_97513<T: Copy>(
        this: *mut Self,
        __a: allocator<DefaultJobState>,
        __args: *mut crate::src::libplatform::default_platform::DefaultPlatform,
        __args_3: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        __args_4: *mut TaskPriority,
        __args_5: *mut i32,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<DefaultJobState>>::__Cr_construct_allocator_DefaultJobState_ref_DefaultJobState_p_4d161::<T>(allocator::<DefaultJobState> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args, __args_3, __args_4, __args_5);
    }
}

impl<T: Copy> __shared_ptr_emplace<__Cr_vector_a38e9<T, allocator<T>>, 24> {
    #[inline]
    pub unsafe fn __Cr___on_zero_shared_ce76f(this: *mut Self) {
        allocator_traits::<allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_destroy_T_T_372_1c663::<T>(
            allocator::<__Cr_vector_a38e9<T, allocator<T>>> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __shared_ptr_emplace<__Cr_vector_a38e9<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>, 24> {
    #[inline]
    pub unsafe fn __Cr___on_zero_shared_ab4e9(this: *mut Self) {
        allocator_traits::<allocator<__Cr_vector_a38e9<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>>>::destroy_allocator_vector_Chunk_ref(allocator::<__Cr_vector_a38e9<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> __shared_ptr_emplace<OnceAction_IgnoreIncomingArguments<ReturnAction_OnceImpl<T, T>>, 16> {
    #[inline]
    pub unsafe fn __Cr___on_zero_shared_67c33(this: *mut Self) {
        allocator_traits::<allocator<OnceAction_IgnoreIncomingArguments<ReturnAction_OnceImpl<T, T>>>>::__Cr_destroy_T_T_372_730d7(allocator::<OnceAction_IgnoreIncomingArguments<ReturnAction_OnceImpl<T, T>>> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr<_Tp, T> {
    pub __ptr_: T,
    pub __cntrl_: *mut __shared_weak_count,
    pub _of: std::marker::PhantomData<_Tp>,
}

impl<_Tp: Copy, T: Copy> rt::Destroy for shared_ptr<_Tp, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr<_Tp, T>) { shared_ptr::<_Tp, T>::dtor(this) }
}

pub type shared_ptr_const_i8_array = shared_ptr<[i8; 0], *const i8>;

#[cfg(feature = "unittests")]
pub type shared_ptr_de95 = shared_ptr<ParamGeneratorInterface<bool>, *const ParamGeneratorInterface<bool>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_0604 = shared_ptr<ParamGeneratorInterface<i32>, *const ParamGeneratorInterface<i32>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_b022 = shared_ptr<ParamGeneratorInterface<path>, *const ParamGeneratorInterface<path>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_34b6 =
    shared_ptr<ParamGeneratorInterface<tuple_bool_bool>, *const ParamGeneratorInterface<tuple_bool_bool>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_ef2c =
    shared_ptr<ParamGeneratorInterface<tuple_i32_TestCaseData>, *const ParamGeneratorInterface<tuple_i32_TestCaseData>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_9389 = shared_ptr<ParamGeneratorInterface<tuple_d5eb>, *const ParamGeneratorInterface<tuple_d5eb>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_297a = shared_ptr<ParamGeneratorInterface<tuple_ce01>, *const ParamGeneratorInterface<tuple_ce01>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_db56 = shared_ptr<ParamGeneratorInterface<tuple_016c>, *const ParamGeneratorInterface<tuple_016c>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_49e9 = shared_ptr<
    ParamGeneratorInterface<tuple_ParameterType_i32>,
    *const ParamGeneratorInterface<tuple_ParameterType_i32>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_0dfe = shared_ptr<
    ParamGeneratorInterface<tuple_ValueType_bool_SharedFlag>,
    *const ParamGeneratorInterface<tuple_ValueType_bool_SharedFlag>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_fa03 = shared_ptr<
    ParamGeneratorInterface<tuple_ValueType_SharedFlag>,
    *const ParamGeneratorInterface<tuple_ValueType_SharedFlag>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_7843 =
    shared_ptr<ParamGeneratorInterface<FlagAndName>, *const ParamGeneratorInterface<FlagAndName>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_e3c4 = shared_ptr<ParamGeneratorInterface<u8>, *const ParamGeneratorInterface<u8>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_c78c =
    shared_ptr<ParamGeneratorInterface<MachineType>, *const ParamGeneratorInterface<MachineType>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_f8e3 = shared_ptr<
    ParamGeneratorInterface<MicrotaskQueueTestConfig>,
    *const ParamGeneratorInterface<MicrotaskQueueTestConfig>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_de19 =
    shared_ptr<ParamGeneratorInterface<ElementAccess>, *const ParamGeneratorInterface<ElementAccess>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_4d50 =
    shared_ptr<ParamGeneratorInterface<SharedOperator>, *const ParamGeneratorInterface<SharedOperator>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_1b88 = shared_ptr<
    ParamGeneratorInterface<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>,
    *const ParamGeneratorInterface<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_af90 =
    shared_ptr<ParamGeneratorInterface<PureOperator>, *const ParamGeneratorInterface<PureOperator>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_93ed =
    shared_ptr<ParamGeneratorInterface<BinaryOperation>, *const ParamGeneratorInterface<BinaryOperation>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_c147 = shared_ptr<
    ParamGeneratorInterface<LoadWithToInt64Extension>,
    *const ParamGeneratorInterface<LoadWithToInt64Extension>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_acf5 = shared_ptr<ParamGeneratorInterface<MachInst2>, *const ParamGeneratorInterface<MachInst2>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_aacc =
    shared_ptr<ParamGeneratorInterface<MemoryAccess>, *const ParamGeneratorInterface<MemoryAccess>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_6082 =
    shared_ptr<ParamGeneratorInterface<AddOrSub128>, *const ParamGeneratorInterface<AddOrSub128>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_7204 =
    shared_ptr<ParamGeneratorInterface<ArchShuffle>, *const ParamGeneratorInterface<ArchShuffle>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_5cdb =
    shared_ptr<ParamGeneratorInterface<BoundedLoop>, *const ParamGeneratorInterface<BoundedLoop>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_0fa3 =
    shared_ptr<ParamGeneratorInterface<BoundedPartialLoop>, *const ParamGeneratorInterface<BoundedPartialLoop>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_d655 =
    shared_ptr<ParamGeneratorInterface<OverflowBinopOp>, *const ParamGeneratorInterface<OverflowBinopOp>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_ccf1 =
    shared_ptr<ParamGeneratorInterface<ShuffleWithZeroInput>, *const ParamGeneratorInterface<ShuffleWithZeroInput>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_5efa =
    shared_ptr<ParamGeneratorInterface<SwizzleConstants>, *const ParamGeneratorInterface<SwizzleConstants>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_3c02 =
    shared_ptr<ParamGeneratorInterface<TestCaseData>, *const ParamGeneratorInterface<TestCaseData>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_07b1 =
    shared_ptr<ParamGeneratorInterface<CompileType>, *const ParamGeneratorInterface<CompileType>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_d886 = shared_ptr<ParamGeneratorInterface<ValueType>, *const ParamGeneratorInterface<ValueType>>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_OnceAction_fn_f22f2 =
    shared_ptr<OnceAction<__Cr_function_7c2b3<usize>>, *mut OnceAction<__Cr_function_7c2b3<usize>>>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_OnceAction_fn_89df8 =
    shared_ptr<OnceAction<__Cr_function_fn_ccfbc>, *mut OnceAction<__Cr_function_fn_ccfbc>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_027c = shared_ptr<
    OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>,
    *mut OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_OnceAction_fn_fc157 =
    shared_ptr<OnceAction<__Cr_function_fn_1027a>, *mut OnceAction<__Cr_function_fn_1027a>>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_OnceAction_fn_a7ddf =
    shared_ptr<OnceAction<__Cr_function_fn_96194>, *mut OnceAction<__Cr_function_fn_96194>>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_OnceAction_fn_02670 =
    shared_ptr<OnceAction<__Cr_function_fn_3eedd>, *mut OnceAction<__Cr_function_fn_3eedd>>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_OnceAction_fn_5608c =
    shared_ptr<OnceAction<__Cr_function_fn_d0930>, *mut OnceAction<__Cr_function_fn_d0930>>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_32115 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<RandomNumberGeneratorTest, i32>,
    *mut ParameterizedTestSuiteInfo_TestInfo<RandomNumberGeneratorTest, i32>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_48e9b = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>,
    *mut ParameterizedTestSuiteInfo_TestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_a4087 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<ExperimentalFlagImplicationTest, FlagAndName>,
    *mut ParameterizedTestSuiteInfo_TestInfo<ExperimentalFlagImplicationTest, FlagAndName>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_ace03 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
    *mut ParameterizedTestSuiteInfo_TestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_e1c50 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<SlotConstraintTest, tuple_ParameterType_i32>,
    *mut ParameterizedTestSuiteInfo_TestInfo<SlotConstraintTest, tuple_ParameterType_i32>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_e090a = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<CommonSharedOperatorTest, SharedOperator>,
    *mut ParameterizedTestSuiteInfo_TestInfo<CommonSharedOperatorTest, SharedOperator>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_70141 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<
        JSSharedOperatorTest,
        crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    >,
    *mut ParameterizedTestSuiteInfo_TestInfo<
        JSSharedOperatorTest,
        crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_d1edd = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<MachineLoadOperatorTest, tuple_ce01>,
    *mut ParameterizedTestSuiteInfo_TestInfo<MachineLoadOperatorTest, tuple_ce01>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_dd7a5 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<MachineStoreOperatorTest, tuple_d5eb>,
    *mut ParameterizedTestSuiteInfo_TestInfo<MachineStoreOperatorTest, tuple_d5eb>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_292c7 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
    *mut ParameterizedTestSuiteInfo_TestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_b1149 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<SimplifiedPureOperatorTest, PureOperator>,
    *mut ParameterizedTestSuiteInfo_TestInfo<SimplifiedPureOperatorTest, PureOperator>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_58c94 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
    *mut ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_47978 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
    *mut ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_a4fb9 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorTestWithParam_MachineType, MachineType>,
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorTestWithParam_MachineType, MachineType>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_8fbc1 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_acf37 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension>,
    *mut ParameterizedTestSuiteInfo_TestInfo<
        TurboshaftInstructionSelectorChangeInt32ToInt64Test,
        LoadWithToInt64Extension,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_e733f = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_906d9 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_36875 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_ac99e = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_d00de = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_03b8b = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<
        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
        ShuffleWithZeroInput,
    >,
    *mut ParameterizedTestSuiteInfo_TestInfo<
        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
        ShuffleWithZeroInput,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_f29e3 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
    *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_01db1 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<BytecodeGeneratorTest, path>,
    *mut ParameterizedTestSuiteInfo_TestInfo<BytecodeGeneratorTest, path>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_26190 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<SourcePositionTest, tuple_i32_TestCaseData>,
    *mut ParameterizedTestSuiteInfo_TestInfo<SourcePositionTest, tuple_i32_TestCaseData>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_99cfa = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicInvalid, tuple_ValueType_bool_SharedFlag>,
    *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicInvalid, tuple_ValueType_bool_SharedFlag>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_9a36f = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicInvalidPacked, tuple_ValueType_SharedFlag>,
    *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicInvalidPacked, tuple_ValueType_SharedFlag>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_89a4d = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicRMWInvalid, tuple_ValueType_bool_SharedFlag>,
    *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicRMWInvalid, tuple_ValueType_bool_SharedFlag>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_22a01 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
    *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_b693c = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestTable64, AddressType>,
    *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestTable64, AddressType>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_42626 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<ParameterizedMemoryProtectionTestWithSignalHandling, tuple_bool_bool>,
    *mut ParameterizedTestSuiteInfo_TestInfo<ParameterizedMemoryProtectionTestWithSignalHandling, tuple_bool_bool>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_4a05c = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<TrapHandlerTest, TrapHandlerStyle>,
    *mut ParameterizedTestSuiteInfo_TestInfo<TrapHandlerTest, TrapHandlerStyle>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo_012c5 = shared_ptr<
    ParameterizedTestSuiteInfo_TestInfo<WasmUseCounterTest, CompileType>,
    *mut ParameterizedTestSuiteInfo_TestInfo<WasmUseCounterTest, CompileType>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_State = shared_ptr<ReturnAction_Impl_State<i32, usize>, *mut ReturnAction_Impl_State<i32, usize>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_OnceImpl_usize =
    shared_ptr<ReturnAction_OnceImpl<i32, usize>, *mut ReturnAction_OnceImpl<i32, usize>>;

#[cfg(feature = "v8")]
pub type shared_ptr_Global_Value = shared_ptr<Global<Value>, *mut Global<Value>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_Maybe_u32 = shared_ptr<Maybe<u32>, *mut Maybe<u32>>;

#[cfg(feature = "v8")]
pub type shared_ptr_UniqueArray_const_u8 = shared_ptr<UniqueArray<u8, *const u8>, *mut UniqueArray<u8, *const u8>>;

#[cfg(feature = "v8")]
pub type shared_ptr_FastApiData_array = shared_ptr<[FastApiData; 0], *mut FastApiData>;

impl<_Tp: Copy> shared_ptr<_Tp, *mut _Tp> {
    #[inline]
    pub unsafe fn __Cr_new_2f63b() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<_Tp>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_mutrtcvoid_870db(p1: *mut rt::c_void) -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<_Tp>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_T_T_383<_Yp: Copy>(__r: shared_ptr<_Yp, *mut _Yp>, __p: *mut _Tp) -> Self {
        let this = Self { __ptr_: __p, __cntrl_: __r.__cntrl_, _of: std::marker::PhantomData };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }

    // LWG-2996
    // We don't backport because it is an evolutionary change.

    #[inline]
    pub unsafe fn new_shared_ptr_UMemory_ref(__r: *mut shared_ptr<UMemory, *mut UMemory>, __p: *mut _Tp) -> Self {
        let this = Self { __ptr_: __p, __cntrl_: (*__r).__cntrl_, _of: std::marker::PhantomData };
        (*__r).__ptr_ = std::ptr::null_mut::<UMemory>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_T_407_d4e4d<_Yp: Copy>(__r: shared_ptr<_Yp, *mut _Yp>) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut _Tp, __cntrl_: __r.__cntrl_, _of: std::marker::PhantomData };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_T_418_2498b<_Yp: Copy>(__r: *mut shared_ptr<_Yp, *mut _Yp>) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_ as *mut _Tp, __cntrl_: (*__r).__cntrl_, _of: std::marker::PhantomData };
        (*__r).__ptr_ = std::ptr::null_mut::<_Yp>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new_T_424(__r: weak_ptr<_Tp>) -> Self {
        let this = Self {
            __ptr_: __r.__ptr_,
            __cntrl_: if !__r.__cntrl_.is_null() { __Cr_lock_ee4ed(__r.__cntrl_) } else { __r.__cntrl_ },
            _of: std::marker::PhantomData,
        };
        if this.__cntrl_.is_null() {
            __throw_bad_weak_ptr();
        }
        this
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_op_assign_T_9eac1(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_T_8c1f9(__r)).0, this);
        this
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn reset(this: *mut Self) { Self::swap(&mut rt::scoped(Self::__Cr_new_2f63b()).0, this); }

    #[inline]
    pub unsafe fn use_count(self) -> isize {
        if !self.__cntrl_.is_null() { __shared_weak_count::use_count(self.__cntrl_) } else { 0 }
    }

    #[inline]
    pub unsafe fn __Cr_to_bool_const_8afed(self) -> bool { !self.get().is_null() }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___create_with_control_block_T_T_590_d1c05<_CntrlBlk: Copy>(
        __p: *mut _Tp,
        __cntrl: *mut _CntrlBlk,
    ) -> Self {
        let mut r = Self::__Cr_new_2f63b();
        let _r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        core::mem::forget(_r);
        r
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___create_with_control_block_T_T_590_df481<const N: usize>(
        __p: *mut _Tp,
        __cntrl: *mut __shared_ptr_emplace<_Tp, N>,
    ) -> Self {
        let mut r = Self::__Cr_new_2f63b();
        let _r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        Self::__enable_weak_this(&raw mut r, r.__ptr_ as *const enable_shared_from_this<_Tp>, r.__ptr_);
        core::mem::forget(_r);
        r
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __enable_weak_this(this: *mut Self, __e: *const enable_shared_from_this<_Tp>, __ptr: *mut _Tp) {
        if !__e.is_null() && (*(__e as *mut enable_shared_from_this<_Tp>)).__weak_this_.expired() {
            weak_ptr::<_Tp>::op_assign_1228(
                &raw mut (*(__e as *mut enable_shared_from_this<_Tp>)).__weak_this_,
                rt::scoped(Self::new_T_T_383::<_Tp>(*this, __ptr)).0,
            );
        }
    }
}

impl<_Tp: Copy, T: Copy> shared_ptr<_Tp, *const T> {
    #[inline]
    pub unsafe fn __Cr_new_f978d() -> Self {
        Self {
            __ptr_: std::ptr::null::<T>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_9d0fb(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_, _of: std::marker::PhantomData };
        (*__r).__ptr_ = std::ptr::null::<T>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_31d8b(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_T_9d0fb(__r)).0, this);
        this
    }
}

impl<_Tp: Copy> shared_ptr<_Tp, *const _Tp> {
    #[inline]
    pub unsafe fn __Cr_new_mutrtcvoid_06b35(p1: *mut rt::c_void) -> Self {
        Self {
            __ptr_: std::ptr::null::<_Tp>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_407_63fd7(__r: shared_ptr<_Tp, *mut _Tp>) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_, _of: std::marker::PhantomData };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_T_418_96f2b(__r: *mut shared_ptr<_Tp, *mut _Tp>) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_, _of: std::marker::PhantomData };
        (*__r).__ptr_ = std::ptr::null_mut::<_Tp>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }

    #[inline]
    pub unsafe fn op_assign_477(this: *mut Self, __r: *mut shared_ptr<_Tp, *mut _Tp>) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_T_418_96f2b(__r)).0, this);
        this
    }

    #[inline]
    pub unsafe fn __Cr_to_bool_const_1dd2b(self) -> bool { !self.get().is_null() }
}

impl<_Tp: Copy, T: Copy> shared_ptr<_Tp, T> {
    #[inline]
    pub unsafe fn __Cr_new_T_d58d3(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_, _of: std::marker::PhantomData };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_op_assign_T_ad9e7(this: *mut Self, __r: Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_T_d58d3(__r)).0, this);
        this
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        __Cr_swap_T_T_41_4e003::<T>(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        __Cr_swap_T_T_41_4e003::<*mut __shared_weak_count>(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }

    #[inline]
    pub unsafe fn get(self) -> T { self.__ptr_ }

    #[inline]
    pub unsafe fn op_deref(self) -> T { self.__ptr_ }

    #[inline]
    pub unsafe fn op_arrow(self) -> T { self.__ptr_ }
}

impl<_Tp: Copy, T: Copy> shared_ptr<_Tp, *mut T> {
    #[inline]
    pub unsafe fn __Cr_new_T_8c1f9(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_, _of: std::marker::PhantomData };
        (*__r).__ptr_ = std::ptr::null_mut::<T>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

#[cfg(feature = "v8")]
impl shared_ptr<ArrayBuffer_Allocator, *mut ArrayBuffer_Allocator> {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn op_assign_466<_Yp: Copy>(this: *mut Self, __r: shared_ptr<_Yp, *mut _Yp>) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_T_407_d4e4d::<_Yp>(__r)).0, this);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr___shared_ptr_default_delete<_Tp, _Yp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Tp, _Yp)>,
}

#[cfg(feature = "unittests")]
pub type shared_ptr_de95___shared_ptr_default_delete_f507 =
    shared_ptr___shared_ptr_default_delete<ParamGeneratorInterface<bool>, ParamGeneratorInterface<bool>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_0604___shared_ptr_default_delete_5967 =
    shared_ptr___shared_ptr_default_delete<ParamGeneratorInterface<i32>, ParamGeneratorInterface<i32>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_b022___shared_ptr_default_delete_3659 =
    shared_ptr___shared_ptr_default_delete<ParamGeneratorInterface<path>, ParamGeneratorInterface<path>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_34b6___shared_ptr_default_delete_1a02 = shared_ptr___shared_ptr_default_delete<
    ParamGeneratorInterface<tuple_bool_bool>,
    ParamGeneratorInterface<tuple_bool_bool>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_ef2c___shared_ptr_default_delete_c0a8 = shared_ptr___shared_ptr_default_delete<
    ParamGeneratorInterface<tuple_i32_TestCaseData>,
    ParamGeneratorInterface<tuple_i32_TestCaseData>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_9389___shared_ptr_default_delete_5456 =
    shared_ptr___shared_ptr_default_delete<ParamGeneratorInterface<tuple_d5eb>, ParamGeneratorInterface<tuple_d5eb>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_297a___shared_ptr_default_delete_9fda =
    shared_ptr___shared_ptr_default_delete<ParamGeneratorInterface<tuple_ce01>, ParamGeneratorInterface<tuple_ce01>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_db56___shared_ptr_default_delete_53e1 =
    shared_ptr___shared_ptr_default_delete<ParamGeneratorInterface<tuple_016c>, ParamGeneratorInterface<tuple_016c>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_49e9___shared_ptr_default_delete_3b5c = shared_ptr___shared_ptr_default_delete<
    ParamGeneratorInterface<tuple_ParameterType_i32>,
    ParamGeneratorInterface<tuple_ParameterType_i32>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_0dfe___shared_ptr_default_delete_a10e = shared_ptr___shared_ptr_default_delete<
    ParamGeneratorInterface<tuple_ValueType_bool_SharedFlag>,
    ParamGeneratorInterface<tuple_ValueType_bool_SharedFlag>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_fa03___shared_ptr_default_delete_62c4 = shared_ptr___shared_ptr_default_delete<
    ParamGeneratorInterface<tuple_ValueType_SharedFlag>,
    ParamGeneratorInterface<tuple_ValueType_SharedFlag>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_7843___shared_ptr_default_delete_4481 =
    shared_ptr___shared_ptr_default_delete<ParamGeneratorInterface<FlagAndName>, ParamGeneratorInterface<FlagAndName>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_e3c4___shared_ptr_default_delete_242e =
    shared_ptr___shared_ptr_default_delete<ParamGeneratorInterface<u8>, ParamGeneratorInterface<u8>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_c78c___shared_ptr_default_delete_73ab =
    shared_ptr___shared_ptr_default_delete<ParamGeneratorInterface<MachineType>, ParamGeneratorInterface<MachineType>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_f8e3___shared_ptr_default_delete_2104 = shared_ptr___shared_ptr_default_delete<
    ParamGeneratorInterface<MicrotaskQueueTestConfig>,
    ParamGeneratorInterface<MicrotaskQueueTestConfig>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_de19___shared_ptr_default_delete_7034 = shared_ptr___shared_ptr_default_delete<
    ParamGeneratorInterface<ElementAccess>,
    ParamGeneratorInterface<ElementAccess>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_4d50___shared_ptr_default_delete_c1ea = shared_ptr___shared_ptr_default_delete<
    ParamGeneratorInterface<SharedOperator>,
    ParamGeneratorInterface<SharedOperator>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_1b88___shared_ptr_default_delete_1ae4 = shared_ptr___shared_ptr_default_delete<
    ParamGeneratorInterface<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>,
    ParamGeneratorInterface<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_af90___shared_ptr_default_delete_e9f0 = shared_ptr___shared_ptr_default_delete<
    ParamGeneratorInterface<PureOperator>,
    ParamGeneratorInterface<PureOperator>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_93ed___shared_ptr_default_delete_09ab = shared_ptr___shared_ptr_default_delete<
    ParamGeneratorInterface<BinaryOperation>,
    ParamGeneratorInterface<BinaryOperation>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_c147___shared_ptr_default_delete_7fb2 = shared_ptr___shared_ptr_default_delete<
    ParamGeneratorInterface<LoadWithToInt64Extension>,
    ParamGeneratorInterface<LoadWithToInt64Extension>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_acf5___shared_ptr_default_delete_1910 =
    shared_ptr___shared_ptr_default_delete<ParamGeneratorInterface<MachInst2>, ParamGeneratorInterface<MachInst2>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_aacc___shared_ptr_default_delete_8c1a = shared_ptr___shared_ptr_default_delete<
    ParamGeneratorInterface<MemoryAccess>,
    ParamGeneratorInterface<MemoryAccess>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_6082___shared_ptr_default_delete_b187 =
    shared_ptr___shared_ptr_default_delete<ParamGeneratorInterface<AddOrSub128>, ParamGeneratorInterface<AddOrSub128>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_7204___shared_ptr_default_delete_017e =
    shared_ptr___shared_ptr_default_delete<ParamGeneratorInterface<ArchShuffle>, ParamGeneratorInterface<ArchShuffle>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_5cdb___shared_ptr_default_delete_589e =
    shared_ptr___shared_ptr_default_delete<ParamGeneratorInterface<BoundedLoop>, ParamGeneratorInterface<BoundedLoop>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_0fa3___shared_ptr_default_delete_4d07 = shared_ptr___shared_ptr_default_delete<
    ParamGeneratorInterface<BoundedPartialLoop>,
    ParamGeneratorInterface<BoundedPartialLoop>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_d655___shared_ptr_default_delete_0d4d = shared_ptr___shared_ptr_default_delete<
    ParamGeneratorInterface<OverflowBinopOp>,
    ParamGeneratorInterface<OverflowBinopOp>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_ccf1___shared_ptr_default_delete_d73a = shared_ptr___shared_ptr_default_delete<
    ParamGeneratorInterface<ShuffleWithZeroInput>,
    ParamGeneratorInterface<ShuffleWithZeroInput>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_5efa___shared_ptr_default_delete_4919 = shared_ptr___shared_ptr_default_delete<
    ParamGeneratorInterface<SwizzleConstants>,
    ParamGeneratorInterface<SwizzleConstants>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_3c02___shared_ptr_default_delete_e22c = shared_ptr___shared_ptr_default_delete<
    ParamGeneratorInterface<TestCaseData>,
    ParamGeneratorInterface<TestCaseData>,
>;

#[cfg(feature = "unittests")]
pub type shared_ptr_07b1___shared_ptr_default_delete_676d =
    shared_ptr___shared_ptr_default_delete<ParamGeneratorInterface<CompileType>, ParamGeneratorInterface<CompileType>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_d886___shared_ptr_default_delete_f40d =
    shared_ptr___shared_ptr_default_delete<ParamGeneratorInterface<ValueType>, ParamGeneratorInterface<ValueType>>;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_96873 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<RandomNumberGeneratorTest, i32>,
        ParameterizedTestSuiteInfo_TestInfo<RandomNumberGeneratorTest, i32>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_e134b =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>,
        ParameterizedTestSuiteInfo_TestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_e4145 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<ExperimentalFlagImplicationTest, FlagAndName>,
        ParameterizedTestSuiteInfo_TestInfo<ExperimentalFlagImplicationTest, FlagAndName>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_aa9da =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
        ParameterizedTestSuiteInfo_TestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_b65e2 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<SlotConstraintTest, tuple_ParameterType_i32>,
        ParameterizedTestSuiteInfo_TestInfo<SlotConstraintTest, tuple_ParameterType_i32>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_d7025 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<CommonSharedOperatorTest, SharedOperator>,
        ParameterizedTestSuiteInfo_TestInfo<CommonSharedOperatorTest, SharedOperator>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_6b545 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<
            JSSharedOperatorTest,
            crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        >,
        ParameterizedTestSuiteInfo_TestInfo<
            JSSharedOperatorTest,
            crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        >,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_750f3 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<MachineLoadOperatorTest, tuple_ce01>,
        ParameterizedTestSuiteInfo_TestInfo<MachineLoadOperatorTest, tuple_ce01>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_24a3d =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<MachineStoreOperatorTest, tuple_d5eb>,
        ParameterizedTestSuiteInfo_TestInfo<MachineStoreOperatorTest, tuple_d5eb>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_78af4 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
        ParameterizedTestSuiteInfo_TestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_bf008 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<SimplifiedPureOperatorTest, PureOperator>,
        ParameterizedTestSuiteInfo_TestInfo<SimplifiedPureOperatorTest, PureOperator>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_a6d38 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
        ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_c42b1 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
        ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_7f135 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorTestWithParam_MachineType, MachineType>,
        ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorTestWithParam_MachineType, MachineType>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_a2b99 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
        ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_8b173 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorChangeInt32ToInt64Test,
            LoadWithToInt64Extension,
        >,
        ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorChangeInt32ToInt64Test,
            LoadWithToInt64Extension,
        >,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_49362 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
        ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_88d1a =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
        ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_fd2e5 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
        ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_77e96 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
        ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_4ad1f =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
        ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_67a2c =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
            ShuffleWithZeroInput,
        >,
        ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
            ShuffleWithZeroInput,
        >,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_b450b =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
        ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_ea1cc =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<BytecodeGeneratorTest, path>,
        ParameterizedTestSuiteInfo_TestInfo<BytecodeGeneratorTest, path>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_61f1b =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<SourcePositionTest, tuple_i32_TestCaseData>,
        ParameterizedTestSuiteInfo_TestInfo<SourcePositionTest, tuple_i32_TestCaseData>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_c831c =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicInvalid, tuple_ValueType_bool_SharedFlag>,
        ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicInvalid, tuple_ValueType_bool_SharedFlag>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_7e7b7 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicInvalidPacked, tuple_ValueType_SharedFlag>,
        ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicInvalidPacked, tuple_ValueType_SharedFlag>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_811fe =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicRMWInvalid, tuple_ValueType_bool_SharedFlag>,
        ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicRMWInvalid, tuple_ValueType_bool_SharedFlag>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_32128 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
        ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_aa880 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestTable64, AddressType>,
        ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestTable64, AddressType>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_5ca78 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<ParameterizedMemoryProtectionTestWithSignalHandling, tuple_bool_bool>,
        ParameterizedTestSuiteInfo_TestInfo<ParameterizedMemoryProtectionTestWithSignalHandling, tuple_bool_bool>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_9cd22 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<TrapHandlerTest, TrapHandlerStyle>,
        ParameterizedTestSuiteInfo_TestInfo<TrapHandlerTest, TrapHandlerStyle>,
    >;

#[cfg(feature = "unittests")]
pub type __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_abad6 =
    shared_ptr___shared_ptr_default_delete<
        ParameterizedTestSuiteInfo_TestInfo<WasmUseCounterTest, CompileType>,
        ParameterizedTestSuiteInfo_TestInfo<WasmUseCounterTest, CompileType>,
    >;

#[cfg(feature = "unittests")]
pub type shared_ptr_State___shared_ptr_default_delete_State_State =
    shared_ptr___shared_ptr_default_delete<ReturnAction_Impl_State<i32, usize>, ReturnAction_Impl_State<i32, usize>>;

#[cfg(feature = "unittests")]
pub type shared_ptr_Maybe_u32___shared_ptr_default_delete_Maybe_u32_Maybe_u32 =
    shared_ptr___shared_ptr_default_delete<Maybe<u32>, Maybe<u32>>;

#[cfg(feature = "v8")]
pub type shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_cee9 =
    shared_ptr___shared_ptr_default_delete<EvaluateCallback, EvaluateCallbackWrapper<Backend_AwaitPromiseCallback>>;

#[cfg(feature = "v8")]
pub type shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_62d1 =
    shared_ptr___shared_ptr_default_delete<EvaluateCallback, EvaluateCallbackWrapper<Backend_CallFunctionOnCallback>>;

#[cfg(feature = "v8")]
pub type shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_f1cc =
    shared_ptr___shared_ptr_default_delete<EvaluateCallback, EvaluateCallbackWrapper<Backend_EvaluateCallback>>;

#[cfg(feature = "v8")]
pub type shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_e890 =
    shared_ptr___shared_ptr_default_delete<EvaluateCallback, EvaluateCallbackWrapper<Backend_RunScriptCallback>>;

//
// std::allocate_shared and std::make_shared
//

#[cfg(feature = "cctest")]
pub unsafe fn __allocate_shared_impl<const N: usize>(
    __alloc: allocator<string>,
    __args: *const [i8; N],
) -> shared_ptr<string, *mut string> {
    rt::local!(guard, __allocation_guard_c650);
    __allocation_guard_c650::__Cr_ctor_T_usize_52_dbd29::<string>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<string, 24>::ctor_allocator_string_i8_array_ref_136::<N>(
        __allocation_guard_c650::__get(guard),
        __alloc,
        __args,
    );
    let control_block = __allocation_guard_c650::__release_ptr(guard);
    shared_ptr::<string, *mut string>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<string, 24>>(
        __shared_ptr_emplace::<string, 24>::__get_elem(control_block),
        control_block,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __allocate_shared_impl_allocator_WasmWrapperHandle_ref(
    __alloc: allocator<WasmWrapperHandle>,
    __args: usize,
    __args_3: usize,
) -> shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle> {
    rt::local!(guard, __allocation_guard_bd16);
    __allocation_guard_bd16::__Cr_ctor_T_usize_52_dbd29::<WasmWrapperHandle>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<WasmWrapperHandle, 16>::ctor_allocator_WasmWrapperHandle(
        __allocation_guard_bd16::__get(guard),
        __alloc,
        __args,
        __args_3,
    );
    let control_block = __allocation_guard_bd16::__release_ptr(guard);
    shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<WasmWrapperHandle, 16>,
    >(__shared_ptr_emplace::<WasmWrapperHandle, 16>::__get_elem(control_block), control_block)
}

#[cfg(feature = "unittests")]
pub unsafe fn __Cr___allocate_shared_impl_allocator_DefaultJobState_ref_DefaultPlatform_p_dbaa3<T: Copy>(
    __alloc: allocator<DefaultJobState>,
    __args: *mut crate::src::libplatform::default_platform::DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> shared_ptr<DefaultJobState, *mut DefaultJobState> {
    rt::local!(guard, __allocation_guard_fa51);
    __allocation_guard_fa51::__Cr_ctor_T_usize_52_dbd29::<DefaultJobState>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<DefaultJobState, 104>::__Cr_ctor_allocator_DefaultJobState_DefaultPlatform_ptr_r_f7c21::<T>(
        __allocation_guard_fa51::__get(guard),
        __alloc,
        __args,
        __args_3,
        __args_4,
        __args_5,
    );
    let control_block = __allocation_guard_fa51::__release_ptr(guard);
    shared_ptr::<DefaultJobState, *mut DefaultJobState>::__create_with_control_block_DefaultJobState_99a1(
        __shared_ptr_emplace::<DefaultJobState, 104>::__get_elem(control_block),
        control_block,
    )
}

#[cfg(feature = "unittests")]
pub unsafe fn __Cr___allocate_shared_impl_allocator_DefaultJobState_ref_DefaultPlatform_p_81447<T: Copy>(
    __alloc: allocator<DefaultJobState>,
    __args: *mut crate::src::libplatform::default_platform::DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    __args_4: *mut TaskPriority,
    __args_5: *mut i32,
) -> shared_ptr<DefaultJobState, *mut DefaultJobState> {
    rt::local!(guard, __allocation_guard_fa51);
    __allocation_guard_fa51::__Cr_ctor_T_usize_52_dbd29::<DefaultJobState>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<DefaultJobState, 104>::__Cr_ctor_allocator_DefaultJobState_DefaultPlatform_ptr_r_97513::<T>(
        __allocation_guard_fa51::__get(guard),
        __alloc,
        __args,
        __args_3,
        __args_4,
        __args_5,
    );
    let control_block = __allocation_guard_fa51::__release_ptr(guard);
    shared_ptr::<DefaultJobState, *mut DefaultJobState>::__create_with_control_block_DefaultJobState_99a1(
        __shared_ptr_emplace::<DefaultJobState, 104>::__get_elem(control_block),
        control_block,
    )
}

#[cfg(feature = "cctest")]
pub unsafe fn allocate_shared<const N: usize>(
    __a: allocator<string>,
    __args: *const [i8; N],
) -> shared_ptr<string, *mut string> {
    __allocate_shared_impl::<N>(__a, __args)
}

#[cfg(feature = "v8")]
pub unsafe fn allocate_shared_allocator_WasmWrapperHandle_ref(
    __a: allocator<WasmWrapperHandle>,
    __args: usize,
    __args_3: usize,
) -> shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle> {
    __allocate_shared_impl_allocator_WasmWrapperHandle_ref(__a, __args, __args_3)
}

#[cfg(feature = "unittests")]
pub unsafe fn __Cr_allocate_shared_allocator_DefaultJobState_ref_DefaultPlatform_p_19219<T: Copy>(
    __a: allocator<DefaultJobState>,
    __args: *mut crate::src::libplatform::default_platform::DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> shared_ptr<DefaultJobState, *mut DefaultJobState> {
    __Cr___allocate_shared_impl_allocator_DefaultJobState_ref_DefaultPlatform_p_dbaa3::<T>(
        __a, __args, __args_3, __args_4, __args_5,
    )
}

#[cfg(feature = "unittests")]
pub unsafe fn __Cr_allocate_shared_allocator_DefaultJobState_ref_DefaultPlatform_p_514a1<T: Copy>(
    __a: allocator<DefaultJobState>,
    __args: *mut crate::src::libplatform::default_platform::DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    __args_4: *mut TaskPriority,
    __args_5: *mut i32,
) -> shared_ptr<DefaultJobState, *mut DefaultJobState> {
    __Cr___allocate_shared_impl_allocator_DefaultJobState_ref_DefaultPlatform_p_81447::<T>(
        __a, __args, __args_3, __args_4, __args_5,
    )
}

#[cfg(feature = "cctest")]
pub unsafe fn make_shared<const N: usize>(__args: *const [i8; N]) -> shared_ptr<string, *mut string> {
    allocate_shared::<N>(rt::zeroed!(allocator<string>), __args)
}

#[cfg(feature = "v8")]
pub unsafe fn make_shared_usize_ref(
    __args: usize,
    __args_2: usize,
) -> shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle> {
    allocate_shared_allocator_WasmWrapperHandle_ref(rt::zeroed!(allocator<WasmWrapperHandle>), __args, __args_2)
}

#[cfg(feature = "unittests")]
pub unsafe fn __Cr_make_shared_DefaultPlatform_ptr_ref_unique_ptr_JobTest_ref__f6b1d<T: Copy>(
    __args: *mut crate::src::libplatform::default_platform::DefaultPlatform,
    __args_2: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    __args_3: *mut TaskPriority,
    __args_4: *const usize,
) -> shared_ptr<DefaultJobState, *mut DefaultJobState> {
    __Cr_allocate_shared_allocator_DefaultJobState_ref_DefaultPlatform_p_19219::<T>(
        rt::zeroed!(allocator<DefaultJobState>),
        __args,
        __args_2,
        __args_3,
        __args_4,
    )
}

#[cfg(feature = "unittests")]
pub unsafe fn __Cr_make_shared_DefaultPlatform_ptr_ref_unique_ptr_JobTest_ref__587c3<T: Copy>(
    __args: *mut crate::src::libplatform::default_platform::DefaultPlatform,
    __args_2: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    __args_3: *mut TaskPriority,
    __args_4: *mut i32,
) -> shared_ptr<DefaultJobState, *mut DefaultJobState> {
    __Cr_allocate_shared_allocator_DefaultJobState_ref_DefaultPlatform_p_514a1::<T>(
        rt::zeroed!(allocator<DefaultJobState>),
        __args,
        __args_2,
        __args_3,
        __args_4,
    )
}

#[inline]
pub unsafe fn op_eq<_Tp: Copy>(__x: shared_ptr<_Tp, *mut _Tp>, __y: shared_ptr<_Tp, *mut _Tp>) -> bool {
    __x.get() == __y.get()
}

#[cfg(feature = "v8")]
pub unsafe fn op_cmp<_Tp: Copy>(__x: shared_ptr<_Tp, *mut _Tp>, __y: shared_ptr<_Tp, *mut _Tp>) -> strong_ordering {
    rt::zeroed!(compare_three_way).call::<_Tp>(__x.get(), __y.get())
}

#[inline]
pub unsafe fn __Cr_op_eq_T_mutrtcvoid_1005_9a7e5<_Tp: Copy>(
    __x: shared_ptr<_Tp, *const _Tp>,
    p2: *mut rt::c_void,
) -> bool {
    !__x.__Cr_to_bool_const_1dd2b()
}

#[inline]
pub unsafe fn __Cr_op_eq_T_mutrtcvoid_1005_5d793<_Tp: Copy>(
    __x: shared_ptr<_Tp, *mut _Tp>,
    p2: *mut rt::c_void,
) -> bool {
    !__x.__Cr_to_bool_const_8afed()
}

#[inline]
pub unsafe fn static_pointer_cast_shared_ptr_BackingStoreBase_ref<_Tp: Copy>(
    __r: shared_ptr<BackingStoreBase, *mut BackingStoreBase>,
) -> shared_ptr<_Tp, *mut _Tp> {
    shared_ptr::<_Tp, *mut _Tp>::new_T_T_383::<BackingStoreBase>(__r, __r.get() as *mut _Tp)
}

// LWG-2996
// We don't backport because it is an evolutionary change.

pub unsafe fn static_pointer_cast<_Tp: Copy>(__r: *mut shared_ptr<UMemory, *mut UMemory>) -> shared_ptr<_Tp, *mut _Tp> {
    shared_ptr::<_Tp, *mut _Tp>::new_shared_ptr_UMemory_ref(__r, (*__r).get() as *mut _Tp)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ptr<_Tp> {
    pub __ptr_: *mut _Tp,
    pub __cntrl_: *mut __shared_weak_count,
}

impl<_Tp: Copy> rt::Destroy for weak_ptr<_Tp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut weak_ptr<_Tp>) { weak_ptr::<_Tp>::dtor(this) }
}

impl<_Tp: Copy> weak_ptr<_Tp> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<_Tp>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }

    #[inline]
    pub unsafe fn new_T_1172(__r: shared_ptr<_Tp, *mut _Tp>) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_T_fe45d(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_T_c68df(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<_Tp>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __release_weak((*this).__cntrl_);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_T_c68df(__r)).0, this);
        this
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn op_assign_1228(this: *mut Self, __r: shared_ptr<_Tp, *mut _Tp>) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_T_1172(__r)).0, this);
        this
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        __Cr_swap_T_T_41_4e003::<*mut _Tp>(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        __Cr_swap_T_T_41_4e003::<*mut __shared_weak_count>(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }

    #[inline]
    pub unsafe fn expired(self) -> bool {
        self.__cntrl_.is_null() || __shared_weak_count::use_count(self.__cntrl_) == 0
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn lock(this: *const Self) -> shared_ptr<_Tp, *mut _Tp> {
        let mut r = shared_ptr::<_Tp, *mut _Tp>::__Cr_new_2f63b();
        let _r = rt::guard(&raw mut r);
        r.__cntrl_ = if !(*this).__cntrl_.is_null() { __Cr_lock_ee4ed((*this).__cntrl_) } else { (*this).__cntrl_ };
        if !r.__cntrl_.is_null() {
            r.__ptr_ = (*this).__ptr_;
        }
        core::mem::forget(_r);
        r
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct enable_shared_from_this<_Tp> {
    pub __weak_this_: weak_ptr<_Tp>,
}

impl<_Tp: Copy> enable_shared_from_this<_Tp> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __weak_this_: weak_ptr::<_Tp>::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { weak_ptr::<_Tp>::dtor(&raw mut (*this).__weak_this_); }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn shared_from_this(this: *mut Self) -> shared_ptr<_Tp, *mut _Tp> {
        shared_ptr::<_Tp, *mut _Tp>::new_T_424((*this).__weak_this_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[cfg(feature = "shell")]
pub type hash_shared_ptr_Worker = hash<shared_ptr<Worker, *mut Worker>>;

#[cfg(feature = "v8")]
pub type hash_shared_ptr_WasmWrapperHandle = hash<shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>>;

#[cfg(feature = "v8")]
pub type hash_shared_ptr_EvaluateCallback = hash<shared_ptr<EvaluateCallback, *mut EvaluateCallback>>;

impl<T: Copy> hash<shared_ptr<T, *mut T>> {
    #[inline]
    pub unsafe fn call(self, __ptr: shared_ptr<T, *mut T>) -> usize {
        rt::zeroed::<__Cr_hash_1c9ed<*mut T>>().call(__ptr.get())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __sp_mut {
    pub __lx_: *mut rt::c_void,
}
