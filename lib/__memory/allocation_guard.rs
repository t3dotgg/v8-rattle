// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h

use crate::include::v8_internal::StrongRootAllocator;
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__memory::allocator::{allocator, allocator_44fc, allocator___list_node_tuple_i8_void_ptr};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::shared_ptr::{__shared_ptr_emplace, shared_ptr};
use crate::lib::__vector::vector::{vector_JsType, vector_u16};
use crate::lib::list::{__list_node, __list_node_261e, __list_node_pair_i8_const_i8_ptr_void_ptr};
use crate::lib::string::basic_string;
use crate::lib::tuple::__Cr_tuple_39ed7;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api::{
    CustomInSandboxAllocator, MetricsRecorder, TestWasmAbortStreamingAfterContextDisposal_Resolver,
};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api_array_buffer::{DummyAllocator, NullptrAllocator};
#[cfg(feature = "fuzzers")]
use crate::test_::fuzzer::wasm::async_::AsyncFuzzerResolver;
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::RarityState;
#[cfg(feature = "shell")]
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
#[cfg(feature = "shell")]
use crate::src::d8::d8::{ModuleEmbedderData, PAInSandboxAllocator, Worker};
#[cfg(feature = "shell")]
use crate::src::d8::d8_platforms::DelayedTasksPlatform_DelayedTaskRunner;
#[cfg(feature = "testing")]
use crate::src::wasm::c_api::{FuncData, ManagedData};
#[cfg(feature = "testing")]
use crate::test_::inspector::frontend_channel::FrontendChannelImpl;
#[cfg(feature = "tests")]
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg::Block;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::LocationReference;
#[cfg(feature = "unittests")]
use crate::lib::__functional::function::{
    __Cr_function_fn_1027a, __Cr_function_fn_3eedd, __Cr_function_fn_96194, __Cr_function_fn_ccfbc,
};
#[cfg(feature = "unittests")]
use crate::lib::__memory::allocator::{
    allocator_0b87, allocator_1ae5, allocator_641b, allocator_6e22, allocator_7986, allocator_822b, allocator_e2ac,
    allocator_eeef,
};
#[cfg(feature = "unittests")]
use crate::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_OnceAction_fn_3e31, __shared_ptr_emplace_OnceAction_fn_61c0,
    __shared_ptr_emplace_OnceImpl_usize_97bf,
};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    tuple_016c, tuple_59c5, tuple_5bd2, tuple_ElementOfImplCorpusType_u8, tuple_ParameterType_i32,
    tuple_ValueType_SharedFlag, tuple_ValueType_bool_SharedFlag, tuple_bool_bool, tuple_ce01, tuple_d5eb, tuple_d73d,
    tuple_f893, tuple_i32_TestCaseData, tuple_string_CopyableAny, tuple_u8_ElementOfImplCorpusType,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler_dispatcher::compiler_dispatcher_unittest::MockPlatform_MockForegroundTaskRunner;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::variant_09ab;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_unittest::DeleteNative;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner;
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
use crate::test_::unittests::wasm::jump_table_assembler_unittest::{JumpTablePatcher, JumpTableRunner};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::streaming_decoder_unittest::EmptyResolver;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_compile_module::WasmCompileHelper_TestResolver;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_metrics_unittest::{CompileResolver, MockPlatform_MockTaskRunner};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::ThreadWithNewIsolate;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    OnceAction, OnceAction_IgnoreIncomingArguments, OnceAction_fn,
    OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, ReturnAction_Maybe_u32_OnceImpl_Maybe_u32,
};
#[cfg(feature = "v8")]
use crate::include::cppgc::default_platform::DefaultPlatform;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::include::v8_wasm::WasmStreaming;
#[cfg(feature = "v8")]
use crate::lib::__memory::allocator::{allocator_0473, allocator_ef09};
#[cfg(feature = "v8")]
use crate::lib::__memory::shared_ptr::__shared_ptr_emplace_19cc;
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::unique_ptr_BasicBlockProfilerData;
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::{
    __Cr_vector_Chunk_72ce0, __Cr_vector_Chunk_9d677, __Cr_vector_Chunk_a85c2, __Cr_vector_Chunk_c13ac,
};
#[cfg(feature = "v8")]
use crate::lib::forward_list::__forward_list_node;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::LocalizedNumberFormatter;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::reldatefmt::RelativeDateTimeFormatter;
#[cfg(feature = "v8")]
use crate::lib::variant::variant_i8_ElementOfImplCorpusType;
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::codegen::assembler::HeapNumberRequest;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::CodeAssemblerLabel;
#[cfg(feature = "v8")]
use crate::src::compiler::control_equivalence::ControlEquivalence_Bracket;
#[cfg(feature = "v8")]
use crate::src::compiler::osr::OsrHelper;
#[cfg(feature = "v8")]
use crate::src::execution::futex_emulation::FutexManagedObjectWaitList;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{Handle_InState_SourceTextModule_2, Handle_InState_SourceTextModule_4};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_heap::CppgcPlatformAdapter;
#[cfg(feature = "v8")]
use crate::src::heap::memory_measurement::MemoryMeasurement_Request;
#[cfg(feature = "v8")]
use crate::src::inspector::injected_script::InjectedScript;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_AsyncCallbacks;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame};
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_label::BytecodeLabel;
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
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler_MessageDetails;
#[cfg(feature = "v8")]
use crate::src::regexp::experimental::experimental_compiler::FilterGroupsCompileVisitor_BFEntry;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::Lookaround;
#[cfg(feature = "v8")]
use crate::src::roots::roots::RootIndex;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_test::CodeCacheForTesting;
#[cfg(feature = "v8")]
use crate::src::sandbox::sandbox::DefaultInSandboxAllocator;
#[cfg(feature = "v8")]
use crate::src::tasks::operations_barrier::OperationsBarrier;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
#[cfg(feature = "v8")]
use crate::src::wasm::streaming_decoder::StreamingDecoder_SectionBuffer;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_coverage::WasmModuleCoverageData;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModuleWireBytesStorage;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_js::{
    AsyncCompilationResolver, AsyncInstantiateCompileResultResolver, WasmModuleCompilation_Impl_Resolver,
};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::WasmModule;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::WasmDispatchTableData;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator};

/// Helper class to allocate memory using an Allocator in an exception safe
/// manner.
///
/// The intended usage of this class is as follows:
///
/// 0
/// 1     __allocation_guard<SomeAllocator> guard(alloc, 10);
/// 2     do_some_initialization_that_may_throw(guard.__get());
/// 3     save_allocated_pointer_in_a_noexcept_operation(guard.__release_ptr());
/// 4
///
/// If line (2) throws an exception during initialization of the memory, the
/// guard's destructor will be called, and the memory will be released using
/// Allocator deallocation. Otherwise, we release the memory from the guard on
/// line (3) in an operation that can't throw -- after that, the guard is not
/// responsible for the memory anymore.
///
/// This is similar to a unique_ptr, except it's easier to use with a
/// custom allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard<_Alloc, T> {
    pub __alloc_: _Alloc,
    pub __n_: usize,
    pub __ptr_: *mut T,
}

#[cfg(feature = "v8")]
pub type __allocation_guard_5c76 =
    __allocation_guard<allocator<__forward_list_node<*const AstRawString>>, __forward_list_node<*const AstRawString>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_8ee9 =
    __allocation_guard<allocator<__forward_list_node<HeapNumberRequest>>, __forward_list_node<HeapNumberRequest>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_b837 = __allocation_guard<
    allocator<__forward_list_node<PendingCompilationErrorHandler_MessageDetails>>,
    __forward_list_node<PendingCompilationErrorHandler_MessageDetails>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_7230 = __allocation_guard<allocator<__list_node<CopyableAny>>, __list_node<CopyableAny>>;

pub type __allocation_guard_a7c7 = __allocation_guard<allocator<__list_node<usize>>, __list_node<usize>>;

pub type __allocation_guard_3283 = __allocation_guard<allocator<__list_node<i32>>, __list_node<i32>>;

pub type __allocation_guard_fb3b =
    __allocation_guard<allocator<__list_node_pair_i8_const_i8_ptr_void_ptr>, __list_node_pair_i8_const_i8_ptr_void_ptr>;

pub type __allocation_guard_165c = __allocation_guard<allocator<__list_node_261e>, __list_node_261e>;

#[cfg(feature = "v8")]
pub type __allocation_guard_1be3 = __allocation_guard<allocator_0473, __list_node<shared_ptr<AsyncStackTrace>>>;

pub type __allocation_guard_1142 =
    __allocation_guard<allocator___list_node_tuple_i8_void_ptr, __list_node<__Cr_tuple_39ed7<i8>>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_8fba = __allocation_guard<allocator<__list_node<tuple_59c5>>, __list_node<tuple_59c5>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_6d82 = __allocation_guard<
    allocator<__list_node<tuple_ElementOfImplCorpusType_u8>>,
    __list_node<tuple_ElementOfImplCorpusType_u8>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_acb5 = __allocation_guard<allocator<__list_node<tuple_5bd2>>, __list_node<tuple_5bd2>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_3035 =
    __allocation_guard<allocator<__list_node<tuple_string_CopyableAny>>, __list_node<tuple_string_CopyableAny>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_7665 =
    __allocation_guard<allocator_822b, __list_node<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_6426 = __allocation_guard<allocator_0b87, __list_node<__Cr_tuple_39ed7<variant_09ab>>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_dd9d = __allocation_guard<allocator<__list_node<tuple_d73d>>, __list_node<tuple_d73d>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_ef5a = __allocation_guard<allocator<__list_node<tuple_f893>>, __list_node<tuple_f893>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_ea28 = __allocation_guard<
    allocator<__list_node<tuple_u8_ElementOfImplCorpusType>>,
    __list_node<tuple_u8_ElementOfImplCorpusType>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_1d64 = __allocation_guard<
    allocator<__list_node<unique_ptr_BasicBlockProfilerData>>,
    __list_node<unique_ptr_BasicBlockProfilerData>,
>;

pub type __allocation_guard_25a0 = __allocation_guard<allocator<__list_node<vector_u16>>, __list_node<vector_u16>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_e806 =
    __allocation_guard<allocator<__list_node<MemoryMeasurement_Request>>, __list_node<MemoryMeasurement_Request>>;

#[cfg(feature = "mksnapshot")]
pub type __allocation_guard_31cd = __allocation_guard<allocator<__list_node<RootIndex>>, __list_node<RootIndex>>;

#[cfg(feature = "builtins")]
pub type __allocation_guard_c266 =
    __allocation_guard<allocator<__list_node<CodeAssemblerLabel>>, __list_node<CodeAssemblerLabel>>;

#[cfg(feature = "torque_base")]
pub type __Cr___allocation_guard_ca2b_5ca2b = __allocation_guard<allocator<__list_node<Block>>, __list_node<Block>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_9bf3 = __allocation_guard<
    allocator<__list_node<DebugSideTableBuilder_EntryBuilder>>,
    __list_node<DebugSideTableBuilder_EntryBuilder>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_0d25 =
    __allocation_guard<allocator<__list_node<JumpTablePatcher>>, __list_node<JumpTablePatcher>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_f4ef =
    __allocation_guard<allocator<__list_node<JumpTableRunner>>, __list_node<JumpTableRunner>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_fd03 =
    __allocation_guard<allocator<__list_node<ThreadWithNewIsolate>>, __list_node<ThreadWithNewIsolate>>;

#[cfg(feature = "cctest")]
pub type __allocation_guard_aa61 =
    __allocation_guard<allocator<__shared_ptr_emplace<MetricsRecorder>>, __shared_ptr_emplace<MetricsRecorder>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_2592 = __allocation_guard<
    allocator<__shared_ptr_emplace<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda>>,
    __shared_ptr_emplace<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_36f1 = __allocation_guard<allocator<__shared_ptr_emplace<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>>, __shared_ptr_emplace<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_f5bb = __allocation_guard<
    allocator<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293>>,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_60c0 = __allocation_guard<
    allocator<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298>>,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_9742 = __allocation_guard<
    allocator<
        __shared_ptr_emplace<
            ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        >,
    >,
    __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    >,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_6162 = __allocation_guard<
    allocator<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335>>,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_67ea = __allocation_guard<
    allocator<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343>>,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_5ef5 = __allocation_guard<
    allocator<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349>>,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_7103 = __allocation_guard<
    allocator<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367>>,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_e588 = __allocation_guard<
    allocator<
        __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392>,
    >,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_8f5b = __allocation_guard<
    allocator<
        __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400>,
    >,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_guard_3a6e_13a6e = __allocation_guard<
    allocator<
        __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406>,
    >,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_1390 = __allocation_guard<
    allocator<
        __shared_ptr_emplace<
            ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        >,
    >,
    __shared_ptr_emplace<ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_guard_ca2b_eca2b = __allocation_guard<
    allocator<
        __shared_ptr_emplace<
            ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        >,
    >,
    __shared_ptr_emplace<ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445>,
>;

#[cfg(feature = "cctest")]
pub type __allocation_guard_feac = __allocation_guard<
    allocator<__shared_ptr_emplace<CustomInSandboxAllocator>>,
    __shared_ptr_emplace<CustomInSandboxAllocator>,
>;

#[cfg(feature = "cctest")]
pub type __allocation_guard_ea07 =
    __allocation_guard<allocator<__shared_ptr_emplace<DummyAllocator>>, __shared_ptr_emplace<DummyAllocator>>;

#[cfg(feature = "cctest")]
pub type __allocation_guard_1b79 =
    __allocation_guard<allocator<__shared_ptr_emplace<NullptrAllocator>>, __shared_ptr_emplace<NullptrAllocator>>;

#[cfg(feature = "cctest")]
pub type __allocation_guard_79f8 = __allocation_guard<
    allocator<__shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposal_Resolver>>,
    __shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposal_Resolver>,
>;

pub type __allocation_guard_0739 =
    __allocation_guard<allocator<__shared_ptr_emplace<bool>>, __shared_ptr_emplace<bool>>;

#[cfg(feature = "samples")]
pub type __allocation_guard_5112 =
    __allocation_guard<allocator<__shared_ptr_emplace<DefaultPlatform>>, __shared_ptr_emplace<DefaultPlatform>>;

#[cfg(feature = "tests")]
pub type __allocation_guard_f11e =
    __allocation_guard<allocator<__shared_ptr_emplace<TestPlatform>>, __shared_ptr_emplace<TestPlatform>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_8fad = __allocation_guard<
    allocator<__shared_ptr_emplace<RelativeDateTimeFormatter>>,
    __shared_ptr_emplace<RelativeDateTimeFormatter>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_f5f4 = __allocation_guard<
    allocator<__shared_ptr_emplace<LocalizedNumberFormatter>>,
    __shared_ptr_emplace<LocalizedNumberFormatter>,
>;

#[cfg(feature = "redline")]
pub type __allocation_guard_cfb1 =
    __allocation_guard<allocator<__shared_ptr_emplace<RarityState>>, __shared_ptr_emplace<RarityState>>;

pub type __allocation_guard_c650 = __allocation_guard<allocator_44fc, __shared_ptr_emplace<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_dc65 =
    __allocation_guard<allocator<__shared_ptr_emplace<tuple_bool_bool>>, __shared_ptr_emplace<tuple_bool_bool>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_5a9d = __allocation_guard<
    allocator<__shared_ptr_emplace<tuple_i32_TestCaseData>>,
    __shared_ptr_emplace<tuple_i32_TestCaseData>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_2ebe =
    __allocation_guard<allocator<__shared_ptr_emplace<tuple_d5eb>>, __shared_ptr_emplace<tuple_d5eb>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_721c =
    __allocation_guard<allocator<__shared_ptr_emplace<tuple_ce01>>, __shared_ptr_emplace<tuple_ce01>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_bddf =
    __allocation_guard<allocator<__shared_ptr_emplace<tuple_016c>>, __shared_ptr_emplace<tuple_016c>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_ad58 = __allocation_guard<
    allocator<__shared_ptr_emplace<tuple_ParameterType_i32>>,
    __shared_ptr_emplace<tuple_ParameterType_i32>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_83c1 = __allocation_guard<
    allocator<__shared_ptr_emplace<tuple_ValueType_bool_SharedFlag>>,
    __shared_ptr_emplace<tuple_ValueType_bool_SharedFlag>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_629d = __allocation_guard<
    allocator<__shared_ptr_emplace<tuple_ValueType_SharedFlag>>,
    __shared_ptr_emplace<tuple_ValueType_SharedFlag>,
>;

pub type __allocation_guard_264f =
    __allocation_guard<allocator<__shared_ptr_emplace<vector_JsType>>, __shared_ptr_emplace<vector_JsType>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_e1d4 = __allocation_guard<
    allocator<__shared_ptr_emplace<__Cr_vector_Chunk_9d677>>,
    __shared_ptr_emplace<__Cr_vector_Chunk_9d677>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_c050 = __allocation_guard<
    allocator<__shared_ptr_emplace<__Cr_vector_Chunk_a85c2>>,
    __shared_ptr_emplace<__Cr_vector_Chunk_a85c2>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_8590 = __allocation_guard<
    allocator<__shared_ptr_emplace<__Cr_vector_Chunk_72ce0>>,
    __shared_ptr_emplace<__Cr_vector_Chunk_72ce0>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_acf8 = __allocation_guard<
    allocator<__shared_ptr_emplace<__Cr_vector_Chunk_c13ac>>,
    __shared_ptr_emplace<__Cr_vector_Chunk_c13ac>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_3fd7 =
    __allocation_guard<allocator<__shared_ptr_emplace_OnceAction_fn_61c0>, __shared_ptr_emplace_OnceAction_fn_61c0>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_5775 =
    __allocation_guard<allocator<__shared_ptr_emplace_OnceAction_fn_3e31>, __shared_ptr_emplace_OnceAction_fn_3e31>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_f3a7 =
    __allocation_guard<allocator_eeef, __shared_ptr_emplace<OnceAction<__Cr_function_fn_ccfbc>>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_a0ea =
    __allocation_guard<allocator_1ae5, __shared_ptr_emplace<OnceAction<__Cr_function_fn_1027a>>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_c509 = __allocation_guard<
    allocator_7986,
    __shared_ptr_emplace<OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_5fde =
    __allocation_guard<allocator_641b, __shared_ptr_emplace<OnceAction<__Cr_function_fn_96194>>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_8683 =
    __allocation_guard<allocator_6e22, __shared_ptr_emplace<OnceAction<__Cr_function_fn_3eedd>>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_1e33 =
    __allocation_guard<allocator<__shared_ptr_emplace<OnceAction_fn>>, __shared_ptr_emplace<OnceAction_fn>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_5102 = __allocation_guard<
    allocator<__shared_ptr_emplace<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction>>,
    __shared_ptr_emplace<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_1b70 =
    __allocation_guard<allocator_e2ac, __shared_ptr_emplace<OnceAction<__Cr_function_fn_d0930>>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_02d3 =
    __allocation_guard<allocator<__shared_ptr_emplace_OnceImpl_usize_97bf>, __shared_ptr_emplace_OnceImpl_usize_97bf>;

pub type __allocation_guard_af5b =
    __allocation_guard<allocator<__shared_ptr_emplace<usize>>, __shared_ptr_emplace<usize>>;

#[cfg(feature = "shell")]
pub type __allocation_guard_5d59 =
    __allocation_guard<allocator<__shared_ptr_emplace<ModuleEmbedderData>>, __shared_ptr_emplace<ModuleEmbedderData>>;

#[cfg(feature = "shell")]
pub type __allocation_guard_b117 =
    __allocation_guard<allocator<__shared_ptr_emplace<AsyncHooksWrap>>, __shared_ptr_emplace<AsyncHooksWrap>>;

#[cfg(feature = "shell")]
pub type __allocation_guard_7c30 = __allocation_guard<
    allocator<__shared_ptr_emplace<DelayedTasksPlatform_DelayedTaskRunner>>,
    __shared_ptr_emplace<DelayedTasksPlatform_DelayedTaskRunner>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_6195 = __allocation_guard<allocator_ef09, __shared_ptr_emplace<Global<Value>>>;

#[cfg(feature = "shell")]
pub type __allocation_guard_0420 = __allocation_guard<
    allocator<__shared_ptr_emplace<PAInSandboxAllocator>>,
    __shared_ptr_emplace<PAInSandboxAllocator>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_3003 = __allocation_guard<
    allocator<__shared_ptr_emplace<WasmModuleCompilation_Impl_Resolver>>,
    __shared_ptr_emplace<WasmModuleCompilation_Impl_Resolver>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_49b3 =
    __allocation_guard<allocator<__shared_ptr_emplace<WasmStreaming>>, __shared_ptr_emplace<WasmStreaming>>;

#[cfg(feature = "shell")]
pub type __allocation_guard_3527 =
    __allocation_guard<allocator<__shared_ptr_emplace<Worker>>, __shared_ptr_emplace<Worker>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_17de = __allocation_guard<allocator<__shared_ptr_emplace_19cc>, __shared_ptr_emplace_19cc>;

#[cfg(feature = "v8")]
pub type __allocation_guard_7cfb = __allocation_guard<
    allocator<__shared_ptr_emplace<AsyncCompilationResolver>>,
    __shared_ptr_emplace<AsyncCompilationResolver>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_78e4 = __allocation_guard<
    allocator<__shared_ptr_emplace<AsyncInstantiateCompileResultResolver>>,
    __shared_ptr_emplace<AsyncInstantiateCompileResultResolver>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_1d9f =
    __allocation_guard<allocator<__shared_ptr_emplace<CodeCacheForTesting>>, __shared_ptr_emplace<CodeCacheForTesting>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_816e = __allocation_guard<
    allocator<__shared_ptr_emplace<CppgcPlatformAdapter>>,
    __shared_ptr_emplace<CppgcPlatformAdapter>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_4097 = __allocation_guard<
    allocator<__shared_ptr_emplace<DefaultInSandboxAllocator>>,
    __shared_ptr_emplace<DefaultInSandboxAllocator>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_ddb3 =
    __allocation_guard<allocator<__shared_ptr_emplace<DeleteNative>>, __shared_ptr_emplace<DeleteNative>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_f984 = __allocation_guard<
    allocator<__shared_ptr_emplace<MockPlatform_MockForegroundTaskRunner>>,
    __shared_ptr_emplace<MockPlatform_MockForegroundTaskRunner>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_6f6c =
    __allocation_guard<allocator<__shared_ptr_emplace<MockTaskRunner>>, __shared_ptr_emplace<MockTaskRunner>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_252f =
    __allocation_guard<allocator<__shared_ptr_emplace<Counters>>, __shared_ptr_emplace<Counters>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_9072 =
    __allocation_guard<allocator<__shared_ptr_emplace<DeleteCounter>>, __shared_ptr_emplace<DeleteCounter>>;

#[cfg(feature = "testing")]
pub type __allocation_guard_92ce =
    __allocation_guard<allocator<__shared_ptr_emplace<FrontendChannelImpl>>, __shared_ptr_emplace<FrontendChannelImpl>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_0839 = __allocation_guard<
    allocator<__shared_ptr_emplace<FutexManagedObjectWaitList>>,
    __shared_ptr_emplace<FutexManagedObjectWaitList>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_6dd2 = __allocation_guard<
    allocator<__shared_ptr_emplace<IcuBreakIteratorWithText>>,
    __shared_ptr_emplace<IcuBreakIteratorWithText>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_ee67 =
    __allocation_guard<allocator<__shared_ptr_emplace<OperationsBarrier>>, __shared_ptr_emplace<OperationsBarrier>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_15d9 = __allocation_guard<
    allocator<__shared_ptr_emplace<WasmDispatchTableData>>,
    __shared_ptr_emplace<WasmDispatchTableData>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_007f = __allocation_guard<
    allocator<__shared_ptr_emplace<WithSharedManagedTag>>,
    __shared_ptr_emplace<WithSharedManagedTag>,
>;

#[cfg(feature = "v8")]
pub type __Cr___allocation_guard_3a6e_c3a6e =
    __allocation_guard<allocator<__shared_ptr_emplace<OsrHelper>>, __shared_ptr_emplace<OsrHelper>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_7354 = __allocation_guard<
    allocator<__shared_ptr_emplace<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner>>,
    __shared_ptr_emplace<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_d683 =
    __allocation_guard<allocator<__shared_ptr_emplace<Recorder>>, __shared_ptr_emplace<Recorder>>;

#[cfg(feature = "torque_base")]
pub type __allocation_guard_7845 =
    __allocation_guard<allocator<__shared_ptr_emplace<LocationReference>>, __shared_ptr_emplace<LocationReference>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_a1df =
    __allocation_guard<allocator<__shared_ptr_emplace<CompileResolver>>, __shared_ptr_emplace<CompileResolver>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_78d4 = __allocation_guard<
    allocator<__shared_ptr_emplace<MockPlatform_MockTaskRunner>>,
    __shared_ptr_emplace<MockPlatform_MockTaskRunner>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_c7dc = __allocation_guard<
    allocator<
        __shared_ptr_emplace<
            crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner,
        >,
    >,
    __shared_ptr_emplace<crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_7916 = __allocation_guard<
    allocator<__shared_ptr_emplace<NativeModuleWireBytesStorage>>,
    __shared_ptr_emplace<NativeModuleWireBytesStorage>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_6f9e =
    __allocation_guard<allocator<__shared_ptr_emplace<TestResolver>>, __shared_ptr_emplace<TestResolver>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_bf4b = __allocation_guard<
    allocator<__shared_ptr_emplace<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver>>,
    __shared_ptr_emplace<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_7fe7 =
    __allocation_guard<allocator<__shared_ptr_emplace<EmptyResolver>>, __shared_ptr_emplace<EmptyResolver>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_a792 = __allocation_guard<
    allocator<__shared_ptr_emplace<crate::test_::unittests::wasm::wasm_metrics_unittest::MetricsRecorder>>,
    __shared_ptr_emplace<crate::test_::unittests::wasm::wasm_metrics_unittest::MetricsRecorder>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_3dfa = __allocation_guard<
    allocator<__shared_ptr_emplace<StreamingDecoder_SectionBuffer>>,
    __shared_ptr_emplace<StreamingDecoder_SectionBuffer>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_11cd = __allocation_guard<
    allocator<__shared_ptr_emplace<WasmCompileHelper_TestResolver>>,
    __shared_ptr_emplace<WasmCompileHelper_TestResolver>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_b26c =
    __allocation_guard<allocator<__shared_ptr_emplace<WasmModule>>, __shared_ptr_emplace<WasmModule>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_3db0 = __allocation_guard<
    allocator<__shared_ptr_emplace<WasmModuleCoverageData>>,
    __shared_ptr_emplace<WasmModuleCoverageData>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_bd16 =
    __allocation_guard<allocator<__shared_ptr_emplace<WasmWrapperHandle>>, __shared_ptr_emplace<WasmWrapperHandle>>;

#[cfg(feature = "fuzzers")]
pub type __allocation_guard_a78a =
    __allocation_guard<allocator<__shared_ptr_emplace<AsyncFuzzerResolver>>, __shared_ptr_emplace<AsyncFuzzerResolver>>;

#[cfg(feature = "fuzzers")]
pub type __allocation_guard_edcf = __allocation_guard<
    allocator<__shared_ptr_emplace<crate::test_::fuzzer::wasm::streaming::TestResolver>>,
    __shared_ptr_emplace<crate::test_::fuzzer::wasm::streaming::TestResolver>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_c080 = __allocation_guard<
    allocator<__shared_ptr_emplace<DefaultForegroundTaskRunner>>,
    __shared_ptr_emplace<DefaultForegroundTaskRunner>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_fa51 =
    __allocation_guard<allocator<__shared_ptr_emplace<DefaultJobState>>, __shared_ptr_emplace<DefaultJobState>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_a1fe = __allocation_guard<
    allocator<__shared_ptr_emplace<DefaultWorkerThreadsTaskRunner>>,
    __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_27dc =
    __allocation_guard<allocator<__shared_ptr_emplace<InjectedScript>>, __shared_ptr_emplace<InjectedScript>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_d2be =
    __allocation_guard<allocator<__shared_ptr_emplace<StackFrame>>, __shared_ptr_emplace<StackFrame>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_9210 =
    __allocation_guard<allocator<__shared_ptr_emplace<V8DebuggerBarrier>>, __shared_ptr_emplace<V8DebuggerBarrier>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_6806 = __allocation_guard<
    allocator<__shared_ptr_emplace<V8HeapProfilerAgentImpl_AsyncCallbacks>>,
    __shared_ptr_emplace<V8HeapProfilerAgentImpl_AsyncCallbacks>,
>;

#[cfg(feature = "testing")]
pub type __allocation_guard_abbc =
    __allocation_guard<allocator<__shared_ptr_emplace<FuncData>>, __shared_ptr_emplace<FuncData>>;

#[cfg(feature = "testing")]
pub type __allocation_guard_8f39 =
    __allocation_guard<allocator<__shared_ptr_emplace<ManagedData>>, __shared_ptr_emplace<ManagedData>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_ec0e = __allocation_guard<RecyclingZoneAllocator<__list_node<i32>>, __list_node<i32>>;

pub type __allocation_guard_5bc4 = __allocation_guard<StrongRootAllocator<__list_node<usize>>, __list_node<usize>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_a94e = __allocation_guard<
    ZoneAllocator<__forward_list_node<Handle_InState_SourceTextModule_4>>,
    __forward_list_node<Handle_InState_SourceTextModule_4>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_58d9 = __allocation_guard<
    ZoneAllocator<__forward_list_node<Handle_InState_SourceTextModule_2>>,
    __forward_list_node<Handle_InState_SourceTextModule_2>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_ea27 = __allocation_guard<ZoneAllocator<__list_node<i32>>, __list_node<i32>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_13b1 = __allocation_guard<ZoneAllocator<__list_node<u32>>, __list_node<u32>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_74e3 =
    __allocation_guard<ZoneAllocator<__list_node<ControlEquivalence_Bracket>>, __list_node<ControlEquivalence_Bracket>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_689d =
    __allocation_guard<ZoneAllocator<__list_node<BytecodeLabel>>, __list_node<BytecodeLabel>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_2ab4 = __allocation_guard<
    ZoneAllocator<__list_node<FilterGroupsCompileVisitor_BFEntry>>,
    __list_node<FilterGroupsCompileVisitor_BFEntry>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_752a =
    __allocation_guard<ZoneAllocator<__list_node<*mut Lookaround>>, __list_node<*mut Lookaround>>;

impl<T: Copy> __allocation_guard<allocator<T>, T> {
    #[inline]
    pub unsafe fn __Cr_ctor_T_usize_52_5bc55(this: *mut Self, __alloc: allocator<T>, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ =
            allocator_traits::<allocator<T>>::__Cr_allocate_T_usize_1ae15(&raw mut (*this).__alloc_, (*this).__n_);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5aaf1(this: *mut Self) { Self::__Cr___destroy_3bc29(this); }

    #[inline]
    pub unsafe fn __Cr_dtor_8ad17(this: *mut Self) { Self::__Cr___destroy_eebbd(this); }

    #[inline]
    pub unsafe fn __Cr___destroy_3bc29(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits::<allocator<T>>::__Cr_deallocate_T_T_usize_3a201(
                &raw mut (*this).__alloc_,
                (*this).__ptr_,
                (*this).__n_,
            );
        }
    }

    #[inline]
    pub unsafe fn __Cr___destroy_eebbd(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits::<allocator<T>>::__Cr_deallocate_T_T_usize_80f13(
                &raw mut (*this).__alloc_,
                (*this).__ptr_,
                (*this).__n_,
            );
        }
    }
}

impl<T: Copy> __allocation_guard<allocator<__shared_ptr_emplace<T>>, __shared_ptr_emplace<T>> {
    #[inline]
    pub unsafe fn __Cr_ctor_T_usize_52_dbd29(this: *mut Self, __alloc: allocator<T>, __n: usize) {
        _ = allocator::<__shared_ptr_emplace<T>>::new::<T>(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits::<allocator<__shared_ptr_emplace<T>>>::__Cr_allocate_T_usize_1ae15(
            &raw mut (*this).__alloc_,
            (*this).__n_,
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __allocation_guard<ZoneAllocator<T>, T> {
    #[inline]
    pub unsafe fn __Cr_ctor_T_usize_52_ba70f(this: *mut Self, __alloc: ZoneAllocator<T>, __n: usize) {
        (*this).__alloc_ = __alloc;
        (*this).__n_ = __n;
        (*this).__ptr_ =
            allocator_traits::<ZoneAllocator<T>>::__Cr_allocate_T_usize_f3f93(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl<_Alloc: Copy, T: Copy> __allocation_guard<_Alloc, T> {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut T {
        // not called __release() because it's a keyword in objective-c++
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<T>();
        tmp
    }

    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut T { (*this).__ptr_ }
}
