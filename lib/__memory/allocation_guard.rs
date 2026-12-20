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
use crate::lib::__memory::allocator::{
    allocator, allocator_3f30, allocator_50cb, allocator___list_node_tuple_i8_void_ptr, allocator_db56,
};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::shared_ptr::{__shared_ptr_emplace, __shared_ptr_emplace_string_allocator_string, shared_ptr};
use crate::lib::__vector::vector::{vector_JsType, vector_u16};
use crate::lib::list::{__list_node, __list_node_261e, __list_node_pair_i8_const_i8_ptr_void_ptr};
use crate::lib::tuple::__Cr_tuple_39ed7;
#[cfg(feature = "cctest")]
use crate::lib::__memory::allocator::{allocator_3a3d, allocator_62a5, allocator_7ea1, allocator_b803, allocator_cd3f};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api::{
    CustomInSandboxAllocator, MetricsRecorder, TestWasmAbortStreamingAfterContextDisposal_Resolver,
};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api_array_buffer::{DummyAllocator, NullptrAllocator};
#[cfg(feature = "fuzzers")]
use crate::lib::__memory::allocator::{allocator_1f49, allocator_f4e8};
#[cfg(feature = "fuzzers")]
use crate::test_::fuzzer::wasm::async_::AsyncFuzzerResolver;
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::RarityState;
#[cfg(feature = "redline")]
use crate::lib::__memory::allocator::allocator_44b7;
#[cfg(feature = "samples")]
use crate::lib::__memory::allocator::allocator_51e4;
#[cfg(feature = "shell")]
use crate::lib::__memory::allocator::{allocator_15ed, allocator_44cb, allocator_985a, allocator_c19e};
#[cfg(feature = "shell")]
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
#[cfg(feature = "shell")]
use crate::src::d8::copies::lib::__memory::shared_ptr::__shared_ptr_emplace_1142;
#[cfg(feature = "shell")]
use crate::src::d8::d8::{ModuleEmbedderData, Worker};
#[cfg(feature = "shell")]
use crate::src::d8::d8_platforms::DelayedTasksPlatform_DelayedTaskRunner;
#[cfg(feature = "testing")]
use crate::lib::__memory::allocator::{allocator_5014, allocator_7bf0, allocator_a1d9};
#[cfg(feature = "testing")]
use crate::src::wasm::c_api::{FuncData, ManagedData};
#[cfg(feature = "testing")]
use crate::test_::inspector::frontend_channel::FrontendChannelImpl;
#[cfg(feature = "tests")]
use crate::lib::__memory::allocator::allocator_9b4c;
#[cfg(feature = "tests")]
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
#[cfg(feature = "torque_base")]
use crate::lib::__memory::allocator::allocator_de51;
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg::Block;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::LocationReference;
#[cfg(feature = "unittests")]
use crate::lib::__memory::allocator::{
    allocator_0b87, allocator_0c7a, allocator_17cc, allocator_1844, allocator_1d39, allocator_208e, allocator_2191,
    allocator_2245, allocator_2638, allocator_2d86, allocator_3b40, allocator_3cba, allocator_45a4, allocator_4abd,
    allocator_5460, allocator_5bcc, allocator_6712, allocator_6aba, allocator_767c, allocator_822b, allocator_8335,
    allocator_9669, allocator_9aa3, allocator_9c8f, allocator_a283, allocator_af17, allocator_b431, allocator_b53f,
    allocator_b5bf, allocator_baf7, allocator_be62, allocator_c329, allocator_c6eb, allocator_d2f0, allocator_d865,
    allocator_df2f, allocator_f0f8, allocator_f212, allocator_f5e3, allocator_fdb8,
};
#[cfg(feature = "unittests")]
use crate::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_88de, __shared_ptr_emplace_OnceAction_fn_1cdc, __shared_ptr_emplace_OnceAction_fn_1e17,
    __shared_ptr_emplace_OnceAction_fn_3e31, __shared_ptr_emplace_OnceAction_fn_61c0,
    __shared_ptr_emplace_OnceAction_fn_6654, __shared_ptr_emplace_OnceAction_fn_c866,
    __shared_ptr_emplace_OnceAction_fn_e0c9, __shared_ptr_emplace_OnceImpl_usize_97bf,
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
    OnceAction_fn, OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
};
#[cfg(feature = "v8")]
use crate::include::cppgc::default_platform::DefaultPlatform;
#[cfg(feature = "v8")]
use crate::include::v8_wasm::WasmStreaming;
#[cfg(feature = "v8")]
use crate::lib::__memory::allocator::{
    allocator_02c1, allocator_0473, allocator_2c5c, allocator_2e0e, allocator_3911, allocator_511a, allocator_511b,
    allocator_5b0f, allocator_5f48, allocator_6724, allocator_6eef, allocator_76a3, allocator_7e11, allocator_813b,
    allocator_843f, allocator_877d, allocator_997b, allocator_9dd9, allocator_a7c2, allocator_a978, allocator_b354,
    allocator_c25c, allocator_c614, allocator_c63d, allocator_c998, allocator_cfcd, allocator_d242, allocator_d93c,
    allocator_e2d2, allocator_ec29, allocator_f154, allocator_f236, allocator_f76d,
};
#[cfg(feature = "v8")]
use crate::lib::__memory::shared_ptr::{__shared_ptr_emplace_19cc, __shared_ptr_emplace_Global_Value_b758};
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
pub type __allocation_guard_aa61 = __allocation_guard<allocator_7ea1, __shared_ptr_emplace<MetricsRecorder, 40>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_2592 = __allocation_guard<
    allocator_5460,
    __shared_ptr_emplace<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda, 8>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_36f1 = __allocation_guard<allocator_9aa3, __shared_ptr_emplace<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, 8>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_f5bb = __allocation_guard<
    allocator_2638,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293, 8>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_60c0 = __allocation_guard<
    allocator_9c8f,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298, 8>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_9742 = __allocation_guard<
    allocator_d865,
    __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        1,
    >,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_6162 = __allocation_guard<
    allocator_af17,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335, 1>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_67ea = __allocation_guard<
    allocator_f0f8,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343, 8>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_5ef5 = __allocation_guard<
    allocator_2d86,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349, 8>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_7103 = __allocation_guard<
    allocator_df2f,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367, 1>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_e588 = __allocation_guard<
    allocator_d2f0,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392, 1>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_8f5b = __allocation_guard<
    allocator_2245,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400, 8>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_guard_3a6e_13a6e = __allocation_guard<
    allocator_3b40,
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406, 8>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_1390 = __allocation_guard<
    allocator_1d39,
    __shared_ptr_emplace<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        8,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_guard_ca2b_eca2b = __allocation_guard<
    allocator_a283,
    __shared_ptr_emplace<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        8,
    >,
>;

#[cfg(feature = "cctest")]
pub type __allocation_guard_feac =
    __allocation_guard<allocator_b803, __shared_ptr_emplace<CustomInSandboxAllocator, 24>>;

#[cfg(feature = "cctest")]
pub type __allocation_guard_ea07 = __allocation_guard<allocator_cd3f, __shared_ptr_emplace<DummyAllocator, 24>>;

#[cfg(feature = "cctest")]
pub type __allocation_guard_1b79 = __allocation_guard<allocator_3a3d, __shared_ptr_emplace<NullptrAllocator, 8>>;

#[cfg(feature = "cctest")]
pub type __allocation_guard_79f8 =
    __allocation_guard<allocator_62a5, __shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposal_Resolver, 8>>;

pub type __allocation_guard_0739 = __allocation_guard<allocator_50cb, __shared_ptr_emplace<bool, 1>>;

#[cfg(feature = "samples")]
pub type __allocation_guard_5112 = __allocation_guard<allocator_51e4, __shared_ptr_emplace<DefaultPlatform, 16>>;

#[cfg(feature = "tests")]
pub type __allocation_guard_f11e = __allocation_guard<allocator_9b4c, __shared_ptr_emplace<TestPlatform, 24>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_8fad =
    __allocation_guard<allocator_b354, __shared_ptr_emplace<RelativeDateTimeFormatter, 88>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_f5f4 =
    __allocation_guard<allocator_f154, __shared_ptr_emplace<LocalizedNumberFormatter, 312>>;

#[cfg(feature = "redline")]
pub type __allocation_guard_cfb1 = __allocation_guard<allocator_44b7, __shared_ptr_emplace<RarityState, 288>>;

pub type __allocation_guard_c650 = __allocation_guard<
    allocator<__shared_ptr_emplace_string_allocator_string>,
    __shared_ptr_emplace_string_allocator_string,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_dc65 = __allocation_guard<allocator_17cc, __shared_ptr_emplace<tuple_bool_bool, 2>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_5a9d = __allocation_guard<allocator_208e, __shared_ptr_emplace<tuple_i32_TestCaseData, 32>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_2ebe = __allocation_guard<allocator_baf7, __shared_ptr_emplace<tuple_d5eb, 3>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_721c = __allocation_guard<allocator_c6eb, __shared_ptr_emplace<tuple_ce01, 3>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_bddf = __allocation_guard<allocator_be62, __shared_ptr_emplace<tuple_016c, 2>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_ad58 = __allocation_guard<allocator_0c7a, __shared_ptr_emplace<tuple_ParameterType_i32, 8>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_83c1 =
    __allocation_guard<allocator_4abd, __shared_ptr_emplace<tuple_ValueType_bool_SharedFlag, 8>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_629d =
    __allocation_guard<allocator_6aba, __shared_ptr_emplace<tuple_ValueType_SharedFlag, 8>>;

pub type __allocation_guard_264f = __allocation_guard<allocator_3f30, __shared_ptr_emplace<vector_JsType, 24>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_e1d4 =
    __allocation_guard<allocator_2e0e, __shared_ptr_emplace<__Cr_vector_Chunk_9d677, 24>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_c050 =
    __allocation_guard<allocator_c614, __shared_ptr_emplace<__Cr_vector_Chunk_a85c2, 24>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_8590 =
    __allocation_guard<allocator_a978, __shared_ptr_emplace<__Cr_vector_Chunk_72ce0, 24>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_acf8 =
    __allocation_guard<allocator_f76d, __shared_ptr_emplace<__Cr_vector_Chunk_c13ac, 24>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_3fd7 =
    __allocation_guard<allocator<__shared_ptr_emplace_OnceAction_fn_61c0>, __shared_ptr_emplace_OnceAction_fn_61c0>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_5775 =
    __allocation_guard<allocator<__shared_ptr_emplace_OnceAction_fn_3e31>, __shared_ptr_emplace_OnceAction_fn_3e31>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_f3a7 =
    __allocation_guard<allocator<__shared_ptr_emplace_OnceAction_fn_6654>, __shared_ptr_emplace_OnceAction_fn_6654>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_a0ea =
    __allocation_guard<allocator<__shared_ptr_emplace_OnceAction_fn_e0c9>, __shared_ptr_emplace_OnceAction_fn_e0c9>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_c509 = __allocation_guard<allocator<__shared_ptr_emplace_88de>, __shared_ptr_emplace_88de>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_5fde =
    __allocation_guard<allocator<__shared_ptr_emplace_OnceAction_fn_1cdc>, __shared_ptr_emplace_OnceAction_fn_1cdc>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_8683 =
    __allocation_guard<allocator<__shared_ptr_emplace_OnceAction_fn_c866>, __shared_ptr_emplace_OnceAction_fn_c866>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_1e33 = __allocation_guard<allocator_b5bf, __shared_ptr_emplace<OnceAction_fn, 32>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_5102 = __allocation_guard<
    allocator_767c,
    __shared_ptr_emplace<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, 16>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_1b70 =
    __allocation_guard<allocator<__shared_ptr_emplace_OnceAction_fn_1e17>, __shared_ptr_emplace_OnceAction_fn_1e17>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_02d3 =
    __allocation_guard<allocator<__shared_ptr_emplace_OnceImpl_usize_97bf>, __shared_ptr_emplace_OnceImpl_usize_97bf>;

pub type __allocation_guard_af5b = __allocation_guard<allocator_db56, __shared_ptr_emplace<usize, 8>>;

#[cfg(feature = "shell")]
pub type __allocation_guard_5d59 = __allocation_guard<allocator_44cb, __shared_ptr_emplace<ModuleEmbedderData, 176>>;

#[cfg(feature = "shell")]
pub type __allocation_guard_b117 = __allocation_guard<allocator_c19e, __shared_ptr_emplace<AsyncHooksWrap, 48>>;

#[cfg(feature = "shell")]
pub type __allocation_guard_7c30 =
    __allocation_guard<allocator_15ed, __shared_ptr_emplace<DelayedTasksPlatform_DelayedTaskRunner, 32>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_6195 =
    __allocation_guard<allocator<__shared_ptr_emplace_Global_Value_b758>, __shared_ptr_emplace_Global_Value_b758>;

#[cfg(feature = "shell")]
pub type __allocation_guard_0420 = __allocation_guard<allocator<__shared_ptr_emplace_1142>, __shared_ptr_emplace_1142>;

#[cfg(feature = "v8")]
pub type __allocation_guard_3003 =
    __allocation_guard<allocator_c63d, __shared_ptr_emplace<WasmModuleCompilation_Impl_Resolver, 40>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_49b3 = __allocation_guard<allocator_997b, __shared_ptr_emplace<WasmStreaming, 8>>;

#[cfg(feature = "shell")]
pub type __allocation_guard_3527 = __allocation_guard<allocator_985a, __shared_ptr_emplace<Worker, 208>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_17de = __allocation_guard<allocator<__shared_ptr_emplace_19cc>, __shared_ptr_emplace_19cc>;

#[cfg(feature = "v8")]
pub type __allocation_guard_7cfb =
    __allocation_guard<allocator_843f, __shared_ptr_emplace<AsyncCompilationResolver, 40>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_78e4 =
    __allocation_guard<allocator_ec29, __shared_ptr_emplace<AsyncInstantiateCompileResultResolver, 48>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_1d9f = __allocation_guard<allocator_a7c2, __shared_ptr_emplace<CodeCacheForTesting, 48>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_816e = __allocation_guard<allocator_cfcd, __shared_ptr_emplace<CppgcPlatformAdapter, 40>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_4097 =
    __allocation_guard<allocator_877d, __shared_ptr_emplace<DefaultInSandboxAllocator, 40>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_ddb3 = __allocation_guard<allocator_3cba, __shared_ptr_emplace<DeleteNative, 1>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_f984 =
    __allocation_guard<allocator_fdb8, __shared_ptr_emplace<MockPlatform_MockForegroundTaskRunner, 16>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_6f6c = __allocation_guard<allocator_5bcc, __shared_ptr_emplace<MockTaskRunner, 24>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_252f = __allocation_guard<allocator_c998, __shared_ptr_emplace<Counters, 8944>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_9072 = __allocation_guard<allocator_b431, __shared_ptr_emplace<DeleteCounter, 8>>;

#[cfg(feature = "testing")]
pub type __allocation_guard_92ce = __allocation_guard<allocator_a1d9, __shared_ptr_emplace<FrontendChannelImpl, 48>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_0839 =
    __allocation_guard<allocator_511a, __shared_ptr_emplace<FutexManagedObjectWaitList, 16>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_6dd2 =
    __allocation_guard<allocator_02c1, __shared_ptr_emplace<IcuBreakIteratorWithText, 16>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_ee67 = __allocation_guard<allocator_e2d2, __shared_ptr_emplace<OperationsBarrier, 32>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_15d9 = __allocation_guard<allocator_7e11, __shared_ptr_emplace<WasmDispatchTableData, 40>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_007f = __allocation_guard<allocator_45a4, __shared_ptr_emplace<WithSharedManagedTag, 4>>;

#[cfg(feature = "v8")]
pub type __Cr___allocation_guard_3a6e_c3a6e = __allocation_guard<allocator_6eef, __shared_ptr_emplace<OsrHelper, 16>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_7354 = __allocation_guard<
    allocator_b53f,
    __shared_ptr_emplace<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner, 24>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_d683 = __allocation_guard<allocator_76a3, __shared_ptr_emplace<Recorder, 104>>;

#[cfg(feature = "torque_base")]
pub type __allocation_guard_7845 = __allocation_guard<allocator_de51, __shared_ptr_emplace<LocationReference, 528>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_a1df = __allocation_guard<allocator_f212, __shared_ptr_emplace<CompileResolver, 40>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_78d4 =
    __allocation_guard<allocator_9669, __shared_ptr_emplace<MockPlatform_MockTaskRunner, 64>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_c7dc = __allocation_guard<
    allocator_f5e3,
    __shared_ptr_emplace<
        crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner,
        136,
    >,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_7916 =
    __allocation_guard<allocator_d242, __shared_ptr_emplace<NativeModuleWireBytesStorage, 24>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_6f9e = __allocation_guard<allocator_1844, __shared_ptr_emplace<TestResolver, 40>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_bf4b = __allocation_guard<
    allocator_2191,
    __shared_ptr_emplace<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver, 32>,
>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_7fe7 = __allocation_guard<allocator_c329, __shared_ptr_emplace<EmptyResolver, 8>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_a792 = __allocation_guard<
    allocator_8335,
    __shared_ptr_emplace<crate::test_::unittests::wasm::wasm_metrics_unittest::MetricsRecorder, 80>,
>;

#[cfg(feature = "v8")]
pub type __allocation_guard_3dfa =
    __allocation_guard<allocator_6724, __shared_ptr_emplace<StreamingDecoder_SectionBuffer, 40>>;

#[cfg(feature = "unittests")]
pub type __allocation_guard_11cd =
    __allocation_guard<allocator_6712, __shared_ptr_emplace<WasmCompileHelper_TestResolver, 16>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_b26c = __allocation_guard<allocator_511b, __shared_ptr_emplace<WasmModule, 824>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_3db0 = __allocation_guard<allocator_f236, __shared_ptr_emplace<WasmModuleCoverageData, 24>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_bd16 = __allocation_guard<allocator_5b0f, __shared_ptr_emplace<WasmWrapperHandle, 16>>;

#[cfg(feature = "fuzzers")]
pub type __allocation_guard_a78a = __allocation_guard<allocator_f4e8, __shared_ptr_emplace<AsyncFuzzerResolver, 32>>;

#[cfg(feature = "fuzzers")]
pub type __allocation_guard_edcf =
    __allocation_guard<allocator_1f49, __shared_ptr_emplace<crate::test_::fuzzer::wasm::streaming::TestResolver, 64>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_c080 =
    __allocation_guard<allocator_c25c, __shared_ptr_emplace<DefaultForegroundTaskRunner, 184>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_fa51 = __allocation_guard<allocator_5f48, __shared_ptr_emplace<DefaultJobState, 104>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_a1fe =
    __allocation_guard<allocator_813b, __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner, 216>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_27dc = __allocation_guard<allocator_d93c, __shared_ptr_emplace<InjectedScript, 208>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_d2be = __allocation_guard<allocator_2c5c, __shared_ptr_emplace<StackFrame, 88>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_9210 = __allocation_guard<allocator_9dd9, __shared_ptr_emplace<V8DebuggerBarrier, 16>>;

#[cfg(feature = "v8")]
pub type __allocation_guard_6806 =
    __allocation_guard<allocator_3911, __shared_ptr_emplace<V8HeapProfilerAgentImpl_AsyncCallbacks, 64>>;

#[cfg(feature = "testing")]
pub type __allocation_guard_abbc = __allocation_guard<allocator_5014, __shared_ptr_emplace<FuncData, 48>>;

#[cfg(feature = "testing")]
pub type __allocation_guard_8f39 = __allocation_guard<allocator_7bf0, __shared_ptr_emplace<ManagedData, 16>>;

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
    pub unsafe fn __Cr_ctor_T_usize_52_dbd29<U: Copy>(this: *mut Self, __alloc: allocator<U>, __n: usize) {
        _ = allocator::<T>::new::<U>(__alloc);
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
