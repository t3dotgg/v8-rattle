// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/bind_front.h, third_party/libc++/src/include/__functional/function.h, third_party/libc++/src/include/__functional/hash.h, third_party/libc++/src/include/__functional/invoke.h, third_party/libc++/src/include/__functional/operations.h, third_party/libc++/src/include/__functional/perfect_forward.h

use std::marker::PhantomData;
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_callbacks::{CrashKeyId, GCCallbackFlags, GCType};
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::include::v8_platform::Task;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_wasm::CompiledWasmModule;
use crate::lib::functional::{
    EqualToVoid, LessVoid, __bind_front_op, __hash_impl, __hash_impl_2, __is_null, __is_null_fn, __is_null_fn_2,
    __perfect_forward_impl, __policy, __policy_func, __policy_func_101, __policy_func_102, __policy_func_103,
    __policy_func_104, __policy_func_119, __policy_func_12, __policy_func_13, __policy_func_14, __policy_func_15,
    __policy_func_17, __policy_func_18, __policy_func_2, __policy_func_20, __policy_func_21, __policy_func_22,
    __policy_func_23, __policy_func_24, __policy_func_25, __policy_func_26, __policy_func_27, __policy_func_28,
    __policy_func_29, __policy_func_30, __policy_func_31, __policy_func_32, __policy_func_33, __policy_func_34,
    __policy_func_35, __policy_func_36, __policy_func_37, __policy_func_38, __policy_func_39, __policy_func_40,
    __policy_func_41, __policy_func_42, __policy_func_43, __policy_func_44, __policy_func_45, __policy_func_46,
    __policy_func_47, __policy_func_48, __policy_func_49, __policy_func_5, __policy_func_50, __policy_func_51,
    __policy_func_52, __policy_func_53, __policy_func_54, __policy_func_55, __policy_func_56, __policy_func_57,
    __policy_func_58, __policy_func_59, __policy_func_60, __policy_func_61, __policy_func_62, __policy_func_63,
    __policy_func_64, __policy_func_65, __policy_func_66, __policy_func_67, __policy_func_68, __policy_func_69,
    __policy_func_7, __policy_func_70, __policy_func_71, __policy_func_74, __policy_func_75, __policy_func_76,
    __policy_func_8, __policy_func_9, __policy_storage, equal_to, function, function_11, function_17, function_18,
    function_2, function_28, function_3, function_31, function_4, function_5, function_6, function_7, function_9,
    greater, hash, invoke_3, less, plus,
};
use crate::lib::json::value::Value;
use crate::lib::map::MapValueString;
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::optional_2;
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleI32I32U8, TupleI32I32U8Allocator, TupleSimd128ArraySimd128, TupleStringBasicStringFlagsU16,
    TupleStringBasicStringFlagsU8, TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, get_mut_ptr_0_member, get_mut_ptr_1_member,
    tuple_1_2,
};
use crate::lib::type_traits::{__invoke_r, __invoke_r_5, false_type};
use crate::lib::utility::pair;
use crate::lib::variant::VariantNumType;
use crate::lib::vector::{
    VectorDriverActionSpec, VectorEdgeSpec, VectorFieldType, VectorFunctionType, VectorFuzzBinopOp, VectorGenericKind,
    VectorI32Array, VectorI32Vector, VectorModuleVector, VectorRecursionGroup, VectorSimd128_2, VectorSimd128_3,
    VectorSimd128_4, VectorSourceModuleSpec, VectorStmtSpec, VectorStringPairValue, VectorSubType,
    VectorSyntheticModuleKind, VectorU16Vector, VectorU8Array16, VectorU8Vector, VectorValType, VectorValueVector,
    VectorWasmOpcode, vector,
};
use crate::src::ast::scopes::DeclarationScope;
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::template_meta_programming::list::List1;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{BoolT, TNode};
use crate::src::common::globals::InlineCacheState;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObservableNodeState;
use crate::src::compiler::simplified_operator::NumberOperationHint;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterfaceMachineLoweringReducer, EmitProjectionReducer};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{V, Word32};
use crate::src::compiler::turboshaft::machine_lowering_reducer::{
    MachineLoweringReducer, MachineLoweringReducerCreateSubstringClosure,
    MachineLoweringReducerCreateSubstringClosure_2, ReduceDoubleArrayMinMaxClosure, ReduceNewArrayClosure,
    ReduceStringLocaleCompareIntlClosure,
};
use crate::src::copies::lib::vector::VectorBool;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::script::ScriptType;
use crate::src::objects::tagged::Tagged;
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::torque::ls::json::JsonValue;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{CanonicalTypeIndex, Nullability, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::zone::zone::Zone;
use crate::test_::common::code_assembler_tester::{
    CodeAssemblerTesterClosure_3, CodeAssemblerTesterClosure_6, CodeAssemblerTesterClosure_9,
};
use crate::test_::unittests::api::api_wasm_unittest::WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure;
use crate::test_::unittests::api::gc_callbacks_unittest::{
    GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure,
    GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2,
};
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterStateKey;
use crate::test_::unittests::compiler::node_test_utils::eq;
use crate::test_::unittests::compiler::sloppy_equality_unittest::{
    JSEqualClosure, SpeculativeNumberEqualClosure, TestSloppyEqualityFactoryOperatorChangeClosure,
    TestSloppyEqualityFactoryOperatorChangeClosure_2,
};
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance,
    LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance,
    LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance,
    LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance,
};
use crate::test_::unittests::copies::lib::type_traits;
use crate::test_::unittests::copies::lib::tuple::{
    TupleI32Set, TupleI32VectorI32, TupleModule, TupleModuleGraphSpec, TupleStringBasicStringI8,
    TupleStringBasicStringString, TupleWasmOpcode, get_member_0, get_member_1,
};
use crate::test_::unittests::copies::lib::type_traits::{__invoke_for_each_input_closure, __invoke_member_ref};
use crate::test_::unittests::copies::lib::utility::eq_use_counter_feature;
use crate::test_::unittests::copies::src::codegen::code_stub_assembler::{
    LogicalAnyClosure, LogicalAnyClosureBoolT, LogicalAnyClosureTestBodyClosure,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerMachineLoweringReducer;
use crate::test_::unittests::execution::microtask_queue_unittest::{
    MicrotaskQueueTestBufferGrowthTestTestBodyClosure, MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2,
    MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3, MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure,
    MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure, MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure,
    MicrotaskQueueTestVisitRootTestTestBodyClosure, MicrotaskQueueTestVisitRootTestTestBodyClosure_2,
};
use crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::{
    CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure,
    CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure,
    CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure,
};
use crate::test_::unittests::heap::heap_unittest::TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure;
use crate::test_::unittests::libplatform::default_platform_unittest::DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure;
use crate::test_::unittests::libplatform::default_worker_threads_task_runner_unittest::{
    DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure,
    DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure_2,
    DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestTestBodyClosure,
    DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure,
    DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure_2,
    DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure,
    DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2,
    DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3,
    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure,
    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2,
    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3,
    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure,
    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2,
    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3,
    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure,
    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2,
    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3,
    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4,
    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5,
    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure,
    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2,
    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3,
    DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure,
    DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure_2, PostingThreadRunClosure,
    SetTimeAndWakeUpRunnerClosure,
};
use crate::test_::unittests::libsampler::signals_and_mutexes_unittest::{
    SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure, SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2,
};
use crate::test_::unittests::objects::swiss_name_dictionary_csa_unittest::CSATestRunner;
use crate::test_::unittests::objects::swiss_name_dictionary_infra::TestSequence;
use crate::test_::unittests::objects::swiss_name_dictionary_shared_tests::{
    SharedSwissTableTestsTestEmptyClosure, SharedSwissTableTestsTestEmptyClosure_2,
    SharedSwissTableTestsTestEmptyClosure_3, SharedSwissTableTestsTestEmptyClosure_4,
    SharedSwissTableTestsTestEmptyClosure_5, TestAddAtBoundariesClosure, TestAllocationClosure,
    TestAtFullCapacityClosure, TestBeyondInitialGroupClosure, TestDeleteAtBoundariesClosure,
    TestOverwritePresentAtBoundariesClosure, TestReAddSameKeyClosure, TestRehashInplaceClosure, TestResize1Closure,
    TestResize2Closure, TestSameH2Closure, TestShrinkClosure, TestShrinkOnDeleteClosure, TestShrinkToInitialClosure,
    TestSimpleAddClosure, TestSimpleDeleteClosure, TestSimpleUpdateClosure, TestUpdateAtBoundariesClosure,
};
use crate::test_::unittests::objects::swiss_name_dictionary_unittest::RuntimeTestRunner;
use crate::test_::unittests::objects::value_serializer_unittest::{
    ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
    ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectClosure, ValueSerializerTestWithHostObjectClosure_2,
    ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4,
    ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3,
    ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4,
    ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2,
    ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure,
    ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure,
};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryFlagsClosure;
use crate::test_::unittests::torque::ls_message_unittest::{
    LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure,
    LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure,
    LanguageServerMessageGotoDefinitionTestTestBodyClosure, LanguageServerMessageGotoDefinitionTestTestBodyClosure_2,
    LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure,
    LanguageServerMessageInitializeRequestTestTestBodyClosure,
    LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure,
    LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure,
    LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure,
};
use crate::test_::unittests::wasm::compilation_cache_unittest::TestModuleSharingBetweenIsolatesClosure;
use crate::test_::unittests::wasm::run_wasm_simd_unittest::{
    RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure, ShuffleKey,
};
use crate::test_::unittests::wasm::run_wasm_unittest::{
    RunWasmI32DivUOnDifferentRegistersClosure, RunWasmI32RemUOnDifferentRegistersClosure,
    RunWasmI32ShrUOnDifferentRegistersClosure, RunWasmI64DivUOnDifferentRegistersClosure,
    RunWasmI64RemUOnDifferentRegistersClosure, RunWasmI64ShrUOnDifferentRegistersClosure,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    Closure, FuzzBinopOp, FuzzExtMulPairwiseTree,
};
use crate::test_::unittests::wasm::streaming_compilation_unittest::{
    RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure,
    RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::BreakPointClosure;
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::{
    NewIsolateScope, WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure,
    WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2,
    WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure,
    WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2,
};
use crate::test_::unittests::wasm::wasm_simd_utils::TSSimd256VerifyScopeClosure;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::ConfigurationClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::googletest_adaptor::GTestTestAdaptorTestBodyClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    ForEachInputClosure, FuzzTestFuzzerImpl, FuzzTestFuzzerImplInput, RuntimeWatchdog,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    ActionIgnoreArgsSharedArrayBuffer, ActionIgnoreArgsU32, OnceActionIgnoreIncomingArguments,
    OnceActionIgnoreIncomingArgumentsU32, OnceImpl, ReturnActionImpl, StdFunctionAdaptor,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{ActionAdaptor, ActionAdaptor_2};
use rt::{Place as _, Ptr, Text as _};

impl __bind_front_op {
    #[inline]
    pub unsafe fn call_fuzz_test_fuzzer_impl(
        self,
        __args: Ptr<rt::MemberFn>,
        __args_2: Ptr<FuzzTestFuzzerImpl>,
        __args_3: string_view,
        __args_4: optional_2<i32>,
        __args_5: Ptr<FuzzTestFuzzerImplInput>,
    ) {
        invoke_member(__args, __args_2, __args_3, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn call_runtime_watchdog(self, __args: Ptr<rt::MemberFn>, __args_2: Ptr<RuntimeWatchdog>) {
        invoke_3::<rt::MemberFn, _, _, _>(__args, __args_2);
    }
}

pub static CREATE_POLICY_TEST_BODY_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_CREATE_SUBSTRING_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_create_substring_closure),
    __destroy: Some(__policy::__large_destroy_c_create_substring_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_7: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_10),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_10),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_14),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_14),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_ACTION_ADAPTOR_8: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_action_adaptor_4),
    __destroy: Some(__policy::__large_destroy_c_action_adaptor_4),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_15: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_18),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_18),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_8: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_11),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_11),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TS_SIMD256_VERIFY_SCOPE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_ts_simd256_verify_scope_closure),
    __destroy: Some(__policy::__large_destroy_c_ts_simd256_verify_scope_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_CREATE_SUBSTRING_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_create_substring_closure_3),
    __destroy: Some(__policy::__large_destroy_c_create_substring_closure_4),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_7: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_9),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_9),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_9: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_15),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_15),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_8: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_16),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_16),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_14: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_19),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_19),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_10: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_14),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_14),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_8),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_8),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_17: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_5),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_5),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_12: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_7),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_7),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_2),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_REDUCE_DOUBLE_ARRAY_MIN_MAX_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_double_array_min_max_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_double_array_min_max_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_LOGICAL_ANY_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_logical_any_closure),
    __destroy: Some(__policy::__large_destroy_c_logical_any_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_ACTION_ADAPTOR_6: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_action_adaptor_3),
    __destroy: Some(__policy::__large_destroy_c_action_adaptor_3),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_9: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_5),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_5),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_5: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_10),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_10),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_13: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_20),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_20),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_U32_ONCE_IMPL: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_u32_once_impl),
    __destroy: Some(__policy::__large_destroy_c_u32_once_impl),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_REDUCE_NEW_ARRAY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_new_array_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_new_array_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_3),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_3),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_6: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_9),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_9),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_ACTION_ADAPTOR_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_action_adaptor),
    __destroy: Some(__policy::__large_destroy_c_action_adaptor),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_20: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_6),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_6),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_11: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_12),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_12),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_SHARED_ARRAY_BUFFER: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_shared_array_buffer),
    __destroy: Some(__policy::__large_destroy_c_shared_array_buffer),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_ACTION_ADAPTOR_7: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_action_adaptor_6),
    __destroy: Some(__policy::__large_destroy_c_action_adaptor_6),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_11: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_13),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_13),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_REDUCTION: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduction),
    __destroy: Some(__policy::__large_destroy_c_reduction),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_REDUCE_STRING_LOCALE_COMPARE_INTL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_string_locale_compare_intl_closure_2),
    __destroy: Some(__policy::__large_destroy_c_reduce_string_locale_compare_intl_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_12: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_12),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_12),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_USIZE_ONCE_IMPL: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_usize_once_impl),
    __destroy: Some(__policy::__large_destroy_c_usize_once_impl),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_10: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_6),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_6),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_ACTION_ADAPTOR_4: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_action_adaptor_7),
    __destroy: Some(__policy::__large_destroy_c_action_adaptor_7),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_4: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_7),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_7),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_6: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_11),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_11),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_USIZE_IMPL: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_usize_impl),
    __destroy: Some(__policy::__large_destroy_c_usize_impl),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_U32_IMPL: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_u32_impl),
    __destroy: Some(__policy::__large_destroy_c_u32_impl),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_16: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_17),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_17),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_ACTION_ADAPTOR: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_action_adaptor_2),
    __destroy: Some(__policy::__large_destroy_c_action_adaptor_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_18: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_4),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_4),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_2),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_ACTION_ADAPTOR_5: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_action_adaptor_5),
    __destroy: Some(__policy::__large_destroy_c_action_adaptor_5),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_19: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_3),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_3),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_ACTION_ADAPTOR_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_action_adaptor_8),
    __destroy: Some(__policy::__large_destroy_c_action_adaptor_8),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_13: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_8),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_8),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_LOGICAL_ANY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_logical_any_closure_2),
    __destroy: Some(__policy::__large_destroy_c_logical_any_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_5: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_4: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_4),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_4),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_14: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_13),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_13),
    __is_null: false,
    __type_info: Ptr::null(),
});

impl __policy {
    pub unsafe extern "C" fn __large_clone_c_logical_any_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<LogicalAnyClosureBoolT>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_logical_any_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<LogicalAnyClosureTestBodyClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_new_array_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<
            ReduceNewArrayClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_double_array_min_max_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<
            ReduceDoubleArrayMinMaxClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_create_substring_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<
            MachineLoweringReducerCreateSubstringClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_create_substring_closure_3(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<
            MachineLoweringReducerCreateSubstringClosure_2<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_string_locale_compare_intl_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<
            ReduceStringLocaleCompareIntlClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_3(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance>(
            Ptr::new(p0),
        )
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_4(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance>(
            Ptr::new(p0),
        )
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_5(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance>(
            Ptr::new(p0),
        )
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_6(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance>(
            Ptr::new(p0),
        )
        .raw()
    }

    #[inline]
    pub unsafe fn __large_clone_test_body_closure(__s: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        let f = __s.cast::<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure>();
        let p =
            rt::operator_new(size_of::<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure>())
                .cast::<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure>();
        p.construct_copy(f);
        p.cast()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_7(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_test_body_closure(Ptr::new(p0)).raw()
    }

    #[inline]
    pub unsafe fn __large_clone_test_body_closure_2(__s: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        let f = __s.cast::<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>();
        let p =
            rt::operator_new(size_of::<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>())
                .cast::<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>();
        p.construct_copy(f);
        p.cast()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_8(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_test_body_closure_2(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_9(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure>(
            Ptr::new(p0),
        )
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_10(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure>(
            Ptr::new(p0),
        )
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_11(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestTestBodyClosure>(
            Ptr::new(p0),
        )
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_12(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure>(
            Ptr::new(p0),
        )
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_13(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2>(
            Ptr::new(p0),
        )
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_14(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3>(
            Ptr::new(p0),
        )
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_15(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4>(
            Ptr::new(p0),
        )
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_16(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5>(
            Ptr::new(p0),
        )
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_17(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_3::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_18(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_3::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_19(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_3::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_20(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_3::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_ts_simd256_verify_scope_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_3::<TSSimd256VerifyScopeClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_u32_impl(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ActionIgnoreArgsU32>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_shared_array_buffer(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ActionIgnoreArgsSharedArrayBuffer>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
            >,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_3(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_4(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_usize_once_impl(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<StdFunctionAdaptor<OnceImpl<i32, usize>>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_5(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_6(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_7(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2>,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_8(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure>,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_u32_once_impl(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_9(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_10(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_11(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3>,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_12(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2>,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_13(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_reduction(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>>(
            Ptr::new(p0),
        )
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_14(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>>(
            Ptr::new(p0),
        )
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_usize_impl(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ReturnActionImpl<i32, usize>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ActionAdaptor<function_2<*mut Isolate>>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ActionAdaptor<function_3<usize>>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_3(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ActionAdaptor<function_17>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_4(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ActionAdaptor<function_18>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_5(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ActionAdaptor<function_2<*mut Isolate, MaybeLocal<Object>>>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_6(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ActionAdaptor_2>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_7(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ActionAdaptor<function_2<*mut Node, Reduction>>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_8(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ActionAdaptor<function_6>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_destroy_c_logical_any_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<LogicalAnyClosureTestBodyClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_logical_any_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<LogicalAnyClosureBoolT>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_new_array_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            ReduceNewArrayClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_double_array_min_max_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            ReduceDoubleArrayMinMaxClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_create_substring_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            MachineLoweringReducerCreateSubstringClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_create_substring_closure_4(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            MachineLoweringReducerCreateSubstringClosure_2<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_string_locale_compare_intl_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            ReduceStringLocaleCompareIntlClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance>(
            Ptr::new(p0),
        )
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_4(p0: *mut rt::c_void) {
        Self::__large_destroy::<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance>(
            Ptr::new(p0),
        )
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_5(p0: *mut rt::c_void) {
        Self::__large_destroy::<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance>(
            Ptr::new(p0),
        )
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_6(p0: *mut rt::c_void) {
        Self::__large_destroy::<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance>(
            Ptr::new(p0),
        )
    }

    #[inline]
    pub unsafe fn __large_destroy_test_body_closure(__s: Ptr<rt::c_void>) {
        if !__s.cast::<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure>().is_null() {
            __s.cast::<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_7(p0: *mut rt::c_void) {
        Self::__large_destroy_test_body_closure(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn __large_destroy_test_body_closure_2(__s: Ptr<rt::c_void>) {
        if !__s.cast::<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>().is_null() {
            __s.cast::<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_8(p0: *mut rt::c_void) {
        Self::__large_destroy_test_body_closure_2(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_9(p0: *mut rt::c_void) {
        Self::__large_destroy::<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure>(
            Ptr::new(p0),
        )
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_10(p0: *mut rt::c_void) {
        Self::__large_destroy::<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure>(
            Ptr::new(p0),
        )
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_11(p0: *mut rt::c_void) {
        Self::__large_destroy::<DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestTestBodyClosure>(
            Ptr::new(p0),
        )
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_12(p0: *mut rt::c_void) {
        Self::__large_destroy::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure>(
            Ptr::new(p0),
        )
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_13(p0: *mut rt::c_void) {
        Self::__large_destroy::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2>(
            Ptr::new(p0),
        )
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_14(p0: *mut rt::c_void) {
        Self::__large_destroy::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3>(
            Ptr::new(p0),
        )
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_15(p0: *mut rt::c_void) {
        Self::__large_destroy::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4>(
            Ptr::new(p0),
        )
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_16(p0: *mut rt::c_void) {
        Self::__large_destroy::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5>(
            Ptr::new(p0),
        )
    }

    #[inline]
    pub unsafe fn __large_destroy_test_body_closure_3(__s: Ptr<rt::c_void>) {
        if !__s.cast::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>().is_null() {
            __s.cast::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_17(p0: *mut rt::c_void) {
        Self::__large_destroy_test_body_closure_3(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn __large_destroy_test_body_closure_4(__s: Ptr<rt::c_void>) {
        if !__s.cast::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>().is_null() {
            __s.cast::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_18(p0: *mut rt::c_void) {
        Self::__large_destroy_test_body_closure_4(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn __large_destroy_test_body_closure_5(__s: Ptr<rt::c_void>) {
        if !__s.cast::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>().is_null() {
            __s.cast::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_19(p0: *mut rt::c_void) {
        Self::__large_destroy_test_body_closure_5(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn __large_destroy_test_body_closure_6(__s: Ptr<rt::c_void>) {
        if !__s.cast::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>().is_null() {
            __s.cast::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_20(p0: *mut rt::c_void) {
        Self::__large_destroy_test_body_closure_6(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn __large_destroy_ts_simd256_verify_scope_closure(__s: Ptr<rt::c_void>) {
        if !__s.cast::<TSSimd256VerifyScopeClosure>().is_null() {
            __s.cast::<TSSimd256VerifyScopeClosure>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_ts_simd256_verify_scope_closure(p0: *mut rt::c_void) {
        Self::__large_destroy_ts_simd256_verify_scope_closure(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_u32_impl(p0: *mut rt::c_void) {
        Self::__large_destroy_impl::<Maybe<u32>, Maybe<u32>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_shared_array_buffer(p0: *mut rt::c_void) {
        Self::__large_destroy_impl::<Local<SharedArrayBuffer>, MaybeLocal<SharedArrayBuffer>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor(p0: *mut rt::c_void) {
        Self::__large_destroy_std_function_adaptor::<
            ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_2(p0: *mut rt::c_void) {
        Self::__large_destroy_std_function_adaptor::<
            ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_3(p0: *mut rt::c_void) {
        Self::__large_destroy_std_function_adaptor::<
            ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_4(p0: *mut rt::c_void) {
        Self::__large_destroy_std_function_adaptor::<
            ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_usize_once_impl(p0: *mut rt::c_void) {
        Self::__large_destroy_std_function_adaptor::<OnceImpl<i32, usize>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_5(p0: *mut rt::c_void) {
        Self::__large_destroy_std_function_adaptor::<
            ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_6(p0: *mut rt::c_void) {
        Self::__large_destroy_std_function_adaptor::<
            ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_7(p0: *mut rt::c_void) {
        Self::__large_destroy_std_function_adaptor::<
            ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_8(p0: *mut rt::c_void) {
        Self::__large_destroy_std_function_adaptor::<
            ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_u32_once_impl(p0: *mut rt::c_void) {
        Self::__large_destroy_std_function_adaptor::<OnceActionIgnoreIncomingArgumentsU32>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_9(p0: *mut rt::c_void) {
        Self::__large_destroy_std_function_adaptor::<
            ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_10(p0: *mut rt::c_void) {
        Self::__large_destroy_std_function_adaptor::<
            ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_11(p0: *mut rt::c_void) {
        Self::__large_destroy_std_function_adaptor::<
            ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_12(p0: *mut rt::c_void) {
        Self::__large_destroy_std_function_adaptor::<
            ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_13(p0: *mut rt::c_void) {
        Self::__large_destroy_std_function_adaptor::<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_reduction(p0: *mut rt::c_void) {
        Self::__large_destroy_std_function_adaptor::<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>(
            Ptr::new(p0),
        )
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_14(p0: *mut rt::c_void) {
        Self::__large_destroy_std_function_adaptor::<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>(
            Ptr::new(p0),
        )
    }

    #[inline]
    pub unsafe fn __large_destroy_usize(__s: Ptr<rt::c_void>) {
        if !__s.cast::<ReturnActionImpl<i32, usize>>().is_null() {
            __s.cast::<ReturnActionImpl<i32, usize>>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_usize_impl(p0: *mut rt::c_void) {
        Self::__large_destroy_usize(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor(p0: *mut rt::c_void) {
        Self::__large_destroy_action_adaptor::<function_2<*mut Isolate>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_2(p0: *mut rt::c_void) {
        Self::__large_destroy_action_adaptor::<function_3<usize>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_3(p0: *mut rt::c_void) {
        Self::__large_destroy_action_adaptor::<function_17>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_4(p0: *mut rt::c_void) {
        Self::__large_destroy_action_adaptor::<function_18>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_5(p0: *mut rt::c_void) {
        Self::__large_destroy_action_adaptor::<function_2<*mut Isolate, MaybeLocal<Object>>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_6(p0: *mut rt::c_void) {
        Self::__large_destroy_action_adaptor::<function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>>(Ptr::new(
            p0,
        ))
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_7(p0: *mut rt::c_void) {
        Self::__large_destroy_action_adaptor::<function_2<*mut Node, Reduction>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_8(p0: *mut rt::c_void) {
        Self::__large_destroy_action_adaptor::<function_6>(Ptr::new(p0))
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Isolate) -> bool> {
    pub unsafe fn __empty_func_plain_isolate(p0: *const __policy_storage, p1: *mut Isolate) -> bool {
        Self::__empty_func_3::<Ptr<Isolate>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_value_serializer_test_with_host_object_closure(
        p0: *const __policy_storage,
        p1: *mut Isolate,
    ) -> bool {
        Self::__call_func_with_arg_3::<ValueSerializerTestWithHostObjectClosure, Ptr<Isolate>, _, _, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor_isolate(
        p0: *const __policy_storage,
        p1: *mut Isolate,
    ) -> bool {
        Self::__call_func_ptr::<
            StdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
            >,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor_isolate_2(
        p0: *const __policy_storage,
        p1: *mut Isolate,
    ) -> bool {
        Self::__call_func_ptr::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor_isolate_3(
        p0: *const __policy_storage,
        p1: *mut Isolate,
    ) -> bool {
        Self::__call_func_ptr::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor_isolate_4(
        p0: *const __policy_storage,
        p1: *mut Isolate,
    ) -> bool {
        Self::__call_func_ptr::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_action_adaptor_isolate(p0: *const __policy_storage, p1: *mut Isolate) -> bool {
        Self::__call_func_ptr::<ActionAdaptor<function_2<*mut Isolate>>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_5() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_isolate),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_value_serializer_test_with_host_object_closure(
        &self,
        __f: Ptr<ValueSerializerTestWithHostObjectClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_value_serializer_test_with_host_object_closure);
        self.m().__policy = __policy::__create::<ValueSerializerTestWithHostObjectClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<ValueSerializerTestWithHostObjectClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectClosure>())
                    .cast::<ValueSerializerTestWithHostObjectClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor(
        &self,
        __f: Ptr<
            StdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
            >,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor_isolate);
        self.m().__policy = __policy::__create::<
            StdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
            >,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<StdFunctionAdaptor<
                    ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
                >>(),
                StdFunctionAdaptor::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(rt::operator_new(size_of::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure>>()).cast::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure>>(), StdFunctionAdaptor::new_move(__f)).cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_2(
        &self,
        __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor_isolate_2);
        self.m().__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>>(), StdFunctionAdaptor::new_move(__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>,
                >())
                .cast::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>>(
                ),
                StdFunctionAdaptor::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_3(
        &self,
        __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor_isolate_3);
        self.m().__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>>(), StdFunctionAdaptor::new_move(__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>,
                >())
                .cast::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>>(
                ),
                StdFunctionAdaptor::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_4(
        &self,
        __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor_isolate_4);
        self.m().__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>>(), StdFunctionAdaptor::new_move(__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(rt::operator_new(size_of::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>>()).cast::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>>(), StdFunctionAdaptor::new_move(__f)).cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor(&self, __f: Ptr<ActionAdaptor<function_2<*mut Isolate>>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_action_adaptor_isolate);
        self.m().__policy = __policy::__create::<ActionAdaptor<function_2<*mut Isolate>>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ActionAdaptor<function_2<*mut Isolate>>>(),
                ActionAdaptor::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ActionAdaptor<function_2<*mut Isolate>>>())
                    .cast::<ActionAdaptor<function_2<*mut Isolate>>>(),
                ActionAdaptor::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_6(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_4(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_16(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_12 {
    pub unsafe fn __empty_func_plain_2(p0: *mut vector<Value, allocator<Value>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_10() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_2),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_22(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_5(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_48(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_2(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorBool, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_3(p0: *mut VectorBool, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_11() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_3),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_23(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_6(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_49(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_3(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_13 {
    pub unsafe fn __empty_func_plain_4(p0: *mut vector<i8, allocator<i8>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_12() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_4),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_24(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_7(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_50(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_4(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_14 {
    pub unsafe fn __empty_func_plain_5(p0: *mut vector<f64, allocator<f64>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_13() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_5),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_25(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_8(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_51(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_5(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_15 {
    pub unsafe fn __empty_func_plain_6(p0: *mut vector<i32, allocator<i32>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __empty_func_plain_72(p0: *mut vector<i32, allocator<i32>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_14() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_6),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_80() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_72),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_26(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_copy_92(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_9(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_76(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_52(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn destroy_119(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_6(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_72(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorI32Array, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_7(p0: *mut VectorI32Array, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_15() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_7),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_27(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_11(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_54(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_7(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorU8Array16, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_8(p0: *mut VectorU8Array16, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_16() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_8),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_28(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_12(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_55(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_8(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorSimd128_2, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_9(p0: *mut VectorSimd128_2, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_17() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_9),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_29(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_13(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_56(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_9(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorSimd128_3, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_10(p0: *mut VectorSimd128_3, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_18() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_10),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_30(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_14(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_57(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_10(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorSimd128_4, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_11(p0: *mut VectorSimd128_4, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_19() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_11),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_31(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_15(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_58(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_11(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_17 {
    pub unsafe fn __empty_func_plain_12(
        p0: *mut vector<MapValueString, allocator<MapValueString>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_20() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_12),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_32(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_16(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_59(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_12(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorStringPairValue, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_13(p0: *mut VectorStringPairValue, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_21() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_13),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_33(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_17(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_60(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_13(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_18 {
    pub unsafe fn __empty_func_plain_14(
        p0: *mut vector<SetI32AllocatorI32, allocator<SetI32AllocatorI32>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_22() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_14),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_34(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_18(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_61(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_14(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_20 {
    pub unsafe fn __empty_func_plain_16(
        p0: *mut vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_24() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_16),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_36(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_20(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_63(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_16(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_21 {
    pub unsafe fn __empty_func_plain_17(
        p0: *mut vector<TupleI32I32U8, allocator<TupleI32I32U8>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_25() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_17),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_37(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_21(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_64(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_17(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_22 {
    pub unsafe fn __empty_func_plain_18(p0: *mut vector<tuple_1_2, allocator<tuple_1_2>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_26() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_18),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_38(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_22(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_65(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_18(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_23 {
    pub unsafe fn __empty_func_plain_19(
        p0: *mut vector<TupleSimd128ArraySimd128, allocator<TupleSimd128ArraySimd128>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_27() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_19),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_39(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_23(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_66(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_19(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_24 {
    pub unsafe fn __empty_func_plain_20(
        p0: *mut vector<TupleI32Set, allocator<TupleI32Set>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_28() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_20),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_40(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_24(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_67(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_20(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_25 {
    pub unsafe fn __empty_func_plain_21(
        p0: *mut vector<TupleStringBasicStringString, allocator<TupleStringBasicStringString>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_29() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_21),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_41(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_25(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_68(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_21(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_26 {
    pub unsafe fn __empty_func_plain_22(
        p0: *mut vector<TupleStringBasicStringFlagsU8, allocator<TupleStringBasicStringFlagsU8>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_30() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_22),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_42(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_26(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_69(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_22(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_27 {
    pub unsafe fn __empty_func_plain_23(
        p0: *mut vector<TupleStringBasicStringFlagsU16, allocator<TupleStringBasicStringFlagsU16>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_31() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_23),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_43(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_27(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_70(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_23(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_28 {
    pub unsafe fn __empty_func_plain_24(
        p0: *mut vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_32() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_24),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_44(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_28(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_71(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_24(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_29 {
    pub unsafe fn __empty_func_plain_25(
        p0: *mut vector<TupleI32VectorI32, allocator<TupleI32VectorI32>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_33() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_25),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_45(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_29(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_72(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_25(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_30 {
    pub unsafe fn __empty_func_plain_26(
        p0: *mut vector<TupleModule, allocator<TupleModule>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_34() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_26),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_46(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_30(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_73(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_26(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_31 {
    pub unsafe fn __empty_func_plain_27(
        p0: *mut vector<TupleModuleGraphSpec, allocator<TupleModuleGraphSpec>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_35() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_27),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_47(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_31(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_74(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_27(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_32 {
    pub unsafe fn __empty_func_plain_28(
        p0: *mut vector<TupleWasmOpcodeBoolSimd128, allocator<TupleWasmOpcodeBoolSimd128>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_36() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_28),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_48(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_32(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_75(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_28(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorWasmOpcode, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_29(p0: *mut VectorWasmOpcode, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_37() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_29),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_49(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_33(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_76(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_29(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_33 {
    pub unsafe fn __empty_func_plain_30(
        p0: *mut vector<TupleWasmOpcode, allocator<TupleWasmOpcode>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_38() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_30),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_50(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_34(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_77(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_30(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_34 {
    pub unsafe fn __empty_func_plain_31(
        p0: *mut vector<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_39() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_31),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_51(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_35(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_78(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_31(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_35 {
    pub unsafe fn __empty_func_plain_32(
        p0: *mut vector<TupleWasmOpcodeSimd128Simd128, allocator<TupleWasmOpcodeSimd128Simd128>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_40() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_32),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_52(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_36(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_79(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_32(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_36 {
    pub unsafe fn __empty_func_plain_33(
        p0: *mut vector<TupleWasmOpcodeWasmOpcodeSimd128, allocator<TupleWasmOpcodeWasmOpcodeSimd128>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_41() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_33),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_53(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_37(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_80(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_33(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorGenericKind, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_34(p0: *mut VectorGenericKind, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_42() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_34),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_54(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_38(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_81(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_34(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorFunctionType, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_35(p0: *mut VectorFunctionType, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_43() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_35),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_55(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_39(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_82(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_35(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_37 {
    pub unsafe fn __empty_func_plain_36(
        p0: *mut vector<VariantNumType, allocator<VariantNumType>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_44() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_36),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_56(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_40(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_83(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_36(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorValueVector, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_37(p0: *mut VectorValueVector, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_45() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_37),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_57(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_41(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_84(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_37(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorI32Vector, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_38(p0: *mut VectorI32Vector, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_46() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_38),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_58(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_42(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_85(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_38(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorU8Vector, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_39(p0: *mut VectorU8Vector, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_47() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_39),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_59(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_43(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_86(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_39(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorU16Vector, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_40(p0: *mut VectorU16Vector, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_48() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_40),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_60(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_44(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_87(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_40(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorDriverActionSpec, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_41(p0: *mut VectorDriverActionSpec, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_49() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_41),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_61(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_45(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_88(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_41(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorEdgeSpec, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_42(p0: *mut VectorEdgeSpec, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_50() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_42),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_62(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_46(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_89(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_42(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorSourceModuleSpec, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_43(p0: *mut VectorSourceModuleSpec, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_51() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_43),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_63(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_47(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_90(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_43(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorStmtSpec, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_44(p0: *mut VectorStmtSpec, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_52() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_44),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_64(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_48(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_91(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_44(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorSyntheticModuleKind, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_45(p0: *mut VectorSyntheticModuleKind, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_53() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_45),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_65(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_49(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_92(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_45(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorFuzzBinopOp, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_46(p0: *mut VectorFuzzBinopOp, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_54() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_46),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_66(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_50(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_93(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_46(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorFieldType, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_47(p0: *mut VectorFieldType, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_55() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_47),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_67(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_51(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_94(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_47(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorModuleVector, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_48(p0: *mut VectorModuleVector, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_56() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_48),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_68(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_52(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_95(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_48(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorRecursionGroup, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_49(p0: *mut VectorRecursionGroup, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_57() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_49),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_69(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_53(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_96(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_49(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorSubType, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_50(p0: *mut VectorSubType, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_58() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_50),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_70(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_54(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_97(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_50(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut VectorValType, *const __policy_storage)> {
    pub unsafe fn __empty_func_plain_51(p0: *mut VectorValType, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_59() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_51),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_71(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_55(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_98(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_51(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_38 {
    pub unsafe fn __empty_func_plain_52(p0: *mut vector<u8, allocator<u8>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_60() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_52),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_72(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_56(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_99(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_52(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_39 {
    pub unsafe fn __empty_func_plain_53(p0: *mut vector<u32, allocator<u32>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __empty_func_plain_75(p0: *mut vector<u32, allocator<u32>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __empty_func_plain_78(p0: *mut vector<u32, allocator<u32>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_61() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_53),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_83() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_75),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_86() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_78),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_73(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_copy_95(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_copy_98(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_57(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_79(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_82(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_100(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn destroy_122(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn destroy_125(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_53(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_75(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_78(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_40 {
    pub unsafe fn __empty_func_plain_54(p0: *mut vector<u16, allocator<u16>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_62() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_54),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_74(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_58(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_101(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_54(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_41 {
    pub unsafe fn __empty_func_plain_55(
        p0: *mut vector<DefaultExportKind, allocator<DefaultExportKind>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_63() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_55),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_75(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_59(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_102(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_55(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_42 {
    pub unsafe fn __empty_func_plain_56(
        p0: *mut vector<DriverActionKind, allocator<DriverActionKind>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_64() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_56),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_76(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_60(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_103(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_56(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_43 {
    pub unsafe fn __empty_func_plain_57(
        p0: *mut vector<DriverActionSpec, allocator<DriverActionSpec>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_65() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_57),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_77(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_61(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_104(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_57(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_44 {
    pub unsafe fn __empty_func_plain_58(p0: *mut vector<EdgeKind, allocator<EdgeKind>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_66() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_58),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_78(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_62(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_105(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_58(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_45 {
    pub unsafe fn __empty_func_plain_59(p0: *mut vector<EdgeSpec, allocator<EdgeSpec>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_67() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_59),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_79(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_63(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_106(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_59(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_46 {
    pub unsafe fn __empty_func_plain_60(
        p0: *mut vector<ModuleGraphSpec, allocator<ModuleGraphSpec>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_68() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_60),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_80(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_64(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_107(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_60(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_47 {
    pub unsafe fn __empty_func_plain_61(p0: *mut vector<OpKind, allocator<OpKind>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_69() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_61),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_81(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_65(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_108(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_61(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_48 {
    pub unsafe fn __empty_func_plain_62(
        p0: *mut vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_70() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_62),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_82(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_66(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_109(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_62(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_49 {
    pub unsafe fn __empty_func_plain_63(p0: *mut vector<StmtSpec, allocator<StmtSpec>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_71() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_63),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_83(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_67(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_110(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_63(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_50 {
    pub unsafe fn __empty_func_plain_64(
        p0: *mut vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_72() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_64),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_84(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_68(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_111(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_64(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_51 {
    pub unsafe fn __empty_func_plain_65(
        p0: *mut vector<ThenExportSpec, allocator<ThenExportSpec>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_73() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_65),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_85(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_69(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_112(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_65(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_52 {
    pub unsafe fn __empty_func_plain_66(
        p0: *mut vector<ThenSettleKind, allocator<ThenSettleKind>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_74() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_66),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_86(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_70(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_113(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_66(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_53 {
    pub unsafe fn __empty_func_plain_67(
        p0: *mut vector<WrapperKind, allocator<WrapperKind>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_75() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_67),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_87(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_71(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_114(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_67(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_54 {
    pub unsafe fn __empty_func_plain_68(
        p0: *mut vector<Flags<i32, i32, i32>, allocator<Flags<i32, i32, i32>>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_76() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_68),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_88(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_72(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_115(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_68(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_55 {
    pub unsafe fn __empty_func_plain_69(
        p0: *mut vector<SharedFlag, allocator<SharedFlag>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_77() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_69),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_89(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_73(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_116(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_69(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_56 {
    pub unsafe fn __empty_func_plain_70(p0: *mut vector<Float32, allocator<Float32>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_78() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_70),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_90(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_74(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_117(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_70(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_57 {
    pub unsafe fn __empty_func_plain_71(p0: *mut vector<Simd128, allocator<Simd128>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_79() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_71),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_91(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_75(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_118(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_71(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_58 {
    pub unsafe fn __empty_func_plain_73(
        p0: *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_81() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_73),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_93(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_77(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_120(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_73(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_59 {
    pub unsafe fn __empty_func_plain_74(
        p0: *mut vector<FuzzExtMulPairwiseTree, allocator<FuzzExtMulPairwiseTree>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_82() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_74),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_94(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_78(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_121(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_74(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_60 {
    pub unsafe fn __empty_func_plain_76(
        p0: *mut vector<Nullability, allocator<Nullability>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_84() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_76),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_96(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_80(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_123(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_76(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_61 {
    pub unsafe fn __empty_func_plain_77(p0: *mut vector<ValueType, allocator<ValueType>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_85() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_77),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_97(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_81(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_124(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_77(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_62 {
    pub unsafe fn __empty_func_plain_79(p0: *mut vector<ArrayType, allocator<ArrayType>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_87() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_79),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_99(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_83(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_126(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_79(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_63 {
    pub unsafe fn __empty_func_plain_80(p0: *mut vector<FieldType, allocator<FieldType>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_88() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_80),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_100(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_84(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_127(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_80(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_64 {
    pub unsafe fn __empty_func_plain_81(
        p0: *mut vector<FunctionType, allocator<FunctionType>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_89() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_81),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_101(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_85(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_128(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_81(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_65 {
    pub unsafe fn __empty_func_plain_82(p0: *mut vector<Module, allocator<Module>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_90() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_82),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_102(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_86(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_129(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_82(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_66 {
    pub unsafe fn __empty_func_plain_83(p0: *mut vector<NumType, allocator<NumType>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_91() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_83),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_103(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_87(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_130(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_83(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_67 {
    pub unsafe fn __empty_func_plain_84(
        p0: *mut vector<RecursionGroup, allocator<RecursionGroup>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_92() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_84),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_104(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_88(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_131(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_84(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_68 {
    pub unsafe fn __empty_func_plain_85(p0: *mut vector<RefType, allocator<RefType>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_93() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_85),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_105(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_89(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_132(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_85(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_69 {
    pub unsafe fn __empty_func_plain_86(
        p0: *mut vector<StructType, allocator<StructType>>,
        p1: *const __policy_storage,
    ) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_94() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_86),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_106(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_90(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_133(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_86(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_70 {
    pub unsafe fn __empty_func_plain_87(p0: *mut vector<SubType, allocator<SubType>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_95() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_87),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_107(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_91(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_134(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_87(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_71 {
    pub unsafe fn __empty_func_plain_88(p0: *mut vector<ValType, allocator<ValType>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_96() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_88),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_108(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_92(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_135(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_88(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_74 {
    pub unsafe fn __empty_func_plain_isolate_object(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__empty_func_6::<Isolate, Ptr<Local<Object>>, Maybe<bool>>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn __call_func_plain_value_serializer_test_with_host_object_closure_object(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_with_2_args::<ValueSerializerTestWithHostObjectClosure_2, Ptr<Isolate>, _, _, _>(
            Ptr::new(p0),
            Ptr::new(p1),
            *p2,
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate_object(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_with_2_args::<
            ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure,
            Ptr<Isolate>,
            _,
            _,
            _,
        >(Ptr::new(p0), Ptr::new(p1), *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate_object_2(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_with_2_args::<
            ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure,
            Ptr<Isolate>,
            _,
            _,
            _,
        >(Ptr::new(p0), Ptr::new(p1), *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate_object_3(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_with_2_args::<
            ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure,
            Ptr<Isolate>,
            _,
            _,
            _,
        >(Ptr::new(p0), Ptr::new(p1), *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate_object_4(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_with_2_args::<
            ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure,
            Ptr<Isolate>,
            _,
            _,
            _,
        >(Ptr::new(p0), Ptr::new(p1), *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate_object_5(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_with_2_args::<
            ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4,
            Ptr<Isolate>,
            _,
            _,
            _,
        >(Ptr::new(p0), Ptr::new(p1), *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate_object_6(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_with_2_args::<
            ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2,
            Ptr<Isolate>,
            _,
            _,
            _,
        >(Ptr::new(p0), Ptr::new(p1), *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate_object_7(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_with_2_args::<
            ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4,
            Ptr<Isolate>,
            _,
            _,
            _,
        >(Ptr::new(p0), Ptr::new(p1), *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate_object_8(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_with_2_args::<
            ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure,
            Ptr<Isolate>,
            _,
            _,
            _,
        >(Ptr::new(p0), Ptr::new(p1), *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor_object(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_isolate::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>,
            _,
        >(Ptr::new(p0), Ptr::new(p1), *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor_object_2(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_isolate::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>,
            _,
        >(Ptr::new(p0), Ptr::new(p1), *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor_object_3(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_isolate::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2>,
            _,
        >(Ptr::new(p0), Ptr::new(p1), *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor_object_4(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_isolate::<
            StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure>,
            _,
        >(Ptr::new(p0), Ptr::new(p1), *p2)
    }

    pub unsafe fn __call_func_plain_action_adaptor_object(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_isolate::<ActionAdaptor<function_17>, _>(Ptr::new(p0), Ptr::new(p1), *p2)
    }

    #[inline]
    pub unsafe fn new_99() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_isolate_object),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_value_serializer_test_with_host_object_closure_2(
        &self,
        __f: Ptr<ValueSerializerTestWithHostObjectClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_value_serializer_test_with_host_object_closure_object);
        self.m().__policy = __policy::__create::<ValueSerializerTestWithHostObjectClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<ValueSerializerTestWithHostObjectClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectClosure_2>())
                    .cast::<ValueSerializerTestWithHostObjectClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_2(
        &self,
        __f: Ptr<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_isolate_object);
        self.m().__policy = __policy::__create::<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure>())
                    .cast::<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_3(
        &self,
        __f: Ptr<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_isolate_object_2);
        self.m().__policy = __policy::__create::<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure>())
                    .cast::<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_4(
        &self,
        __f: Ptr<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_isolate_object_3);
        self.m().__policy = __policy::__create::<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure>())
                    .cast::<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_5(
        &self,
        __f: Ptr<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_isolate_object_4);
        self.m().__policy =
            __policy::__create::<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure>())
                    .cast::<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_6(
        &self,
        __f: Ptr<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_isolate_object_5);
        self.m().__policy =
            __policy::__create::<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(
                    size_of::<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4>(),
                )
                .cast::<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_7(
        &self,
        __f: Ptr<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_isolate_object_6);
        self.m().__policy =
            __policy::__create::<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(
                    size_of::<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2>(),
                )
                .cast::<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_8(
        &self,
        __f: Ptr<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_isolate_object_7);
        self.m().__policy =
            __policy::__create::<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4,
                >())
                .cast::<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_9(
        &self,
        __f: Ptr<ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_isolate_object_8);
        self.m().__policy = __policy::__create::<
            ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure,
                >())
                .cast::<ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_5(
        &self,
        __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor_object);
        self.m().__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>>(), StdFunctionAdaptor::new_move(__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>,
                >())
                .cast::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>>(),
                StdFunctionAdaptor::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_6(
        &self,
        __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor_object_2);
        self.m().__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>>(), StdFunctionAdaptor::new_move(__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(rt::operator_new(size_of::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>>()).cast::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>>(), StdFunctionAdaptor::new_move(__f)).cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_7(
        &self,
        __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor_object_3);
        self.m().__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2>,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<StdFunctionAdaptor<
                    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
                >>(),
                StdFunctionAdaptor::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() =
                rt::new_at(
                    rt::operator_new(size_of::<
                        StdFunctionAdaptor<
                            ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
                        >,
                    >())
                    .cast::<StdFunctionAdaptor<
                        ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
                    >>(),
                    StdFunctionAdaptor::new_move(__f),
                )
                .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_8(
        &self,
        __f: Ptr<
            StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure>,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor_object_4);
        self.m().__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure>,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<StdFunctionAdaptor<
                    ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
                >>(),
                StdFunctionAdaptor::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    StdFunctionAdaptor<
                        ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
                    >,
                >())
                .cast::<StdFunctionAdaptor<
                    ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
                >>(),
                StdFunctionAdaptor::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor_3(&self, __f: Ptr<ActionAdaptor<function_17>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_action_adaptor_object);
        self.m().__policy = __policy::__create::<ActionAdaptor<function_17>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<ActionAdaptor<function_17>>(), ActionAdaptor::new_move(__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ActionAdaptor<function_17>>()).cast::<ActionAdaptor<function_17>>(),
                ActionAdaptor::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_111(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_94(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_155(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_75 {
    pub unsafe fn __empty_func_plain_isolate_shared_array_buffer(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        Self::__empty_func_6::<Isolate, Ptr<Local<SharedArrayBuffer>>, Maybe<u32>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    #[inline]
    pub unsafe fn __call_func_u32_impl(
        __buf: Ptr<__policy_storage>,
        mut __args: Ptr<Isolate>,
        __args_2: Ptr<Local<SharedArrayBuffer>>,
    ) -> Maybe<u32> {
        let func = (*__buf.__large()).cast::<ActionIgnoreArgsU32>();
        __invoke_r(func, __args.p(), __args_2)
    }

    pub unsafe fn __call_func_plain_u32_impl(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        Self::__call_func_u32_impl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn __call_func_u32_once_impl(
        __buf: Ptr<__policy_storage>,
        mut __args: Ptr<Isolate>,
        __args_2: Ptr<Local<SharedArrayBuffer>>,
    ) -> Maybe<u32> {
        let func = (*__buf.__large()).cast::<StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>>();
        __invoke_r::<_, _, Local<SharedArrayBuffer>, _, _, _, _, _>(*func, __args.p(), __args_2)
    }

    pub unsafe fn __call_func_plain_u32_once_impl(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        Self::__call_func_u32_once_impl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn __call_func_plain_action_adaptor_shared_array_buffer(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        Self::__call_func_isolate::<ActionAdaptor<function_18>, _>(Ptr::new(p0), Ptr::new(p1), *p2)
    }

    #[inline]
    pub unsafe fn new_100() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_isolate_shared_array_buffer),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_u32_impl(&self, __f: Ptr<ActionIgnoreArgsU32>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_u32_impl);
        self.m().__policy = __policy::__create::<ActionIgnoreArgsU32>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<ActionIgnoreArgsU32>(), ActionIgnoreArgsU32::new_move(*__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ActionIgnoreArgsU32>()).cast::<ActionIgnoreArgsU32>(),
                ActionIgnoreArgsU32::new_move(*__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_u32_once_impl(
        &self,
        __f: Ptr<StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_u32_once_impl);
        self.m().__policy = __policy::__create::<StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>>(),
                StdFunctionAdaptor::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>>())
                    .cast::<StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>>(),
                StdFunctionAdaptor::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor_4(&self, __f: Ptr<ActionAdaptor<function_18>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_action_adaptor_shared_array_buffer);
        self.m().__policy = __policy::__create::<ActionAdaptor<function_18>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<ActionAdaptor<function_18>>(), ActionAdaptor::new_move(__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ActionAdaptor<function_18>>()).cast::<ActionAdaptor<function_18>>(),
                ActionAdaptor::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_112(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_95(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_156(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Isolate) -> MaybeLocal<Object>> {
    pub unsafe fn __empty_func_plain_isolate_2(p0: *const __policy_storage, p1: *mut Isolate) -> MaybeLocal<Object> {
        Self::__empty_func_3::<Ptr<Isolate>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate(
        p0: *const __policy_storage,
        p1: *mut Isolate,
    ) -> MaybeLocal<Object> {
        Self::__call_func_test_body_closure_policy_storage::<
            ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate_2(
        p0: *const __policy_storage,
        p1: *mut Isolate,
    ) -> MaybeLocal<Object> {
        Self::__call_func_test_body_closure_policy_storage::<
            ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate_3(
        p0: *const __policy_storage,
        p1: *mut Isolate,
    ) -> MaybeLocal<Object> {
        Self::__call_func_test_body_closure_policy_storage::<
            ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate_4(
        p0: *const __policy_storage,
        p1: *mut Isolate,
    ) -> MaybeLocal<Object> {
        Self::__call_func_test_body_closure_policy_storage::<
            ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate_5(
        p0: *const __policy_storage,
        p1: *mut Isolate,
    ) -> MaybeLocal<Object> {
        Self::__call_func_test_body_closure_policy_storage::<
            ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor_isolate_5(
        p0: *const __policy_storage,
        p1: *mut Isolate,
    ) -> MaybeLocal<Object> {
        Self::__call_func_test_body_closure_std_function_adaptor::<
            ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor_isolate_6(
        p0: *const __policy_storage,
        p1: *mut Isolate,
    ) -> MaybeLocal<Object> {
        Self::__call_func_test_body_closure_std_function_adaptor::<
            ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor_isolate_7(
        p0: *const __policy_storage,
        p1: *mut Isolate,
    ) -> MaybeLocal<Object> {
        Self::__call_func_test_body_closure_std_function_adaptor::<
            ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor_isolate_8(
        p0: *const __policy_storage,
        p1: *mut Isolate,
    ) -> MaybeLocal<Object> {
        Self::__call_func_test_body_closure_std_function_adaptor::<
            ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_action_adaptor_isolate_2(
        p0: *const __policy_storage,
        p1: *mut Isolate,
    ) -> MaybeLocal<Object> {
        Self::__call_func_ptr::<ActionAdaptor<function_2<*mut Isolate, MaybeLocal<Object>>>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_101() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_isolate_2),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_10(
        &self,
        __f: Ptr<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_isolate);
        self.m().__policy =
            __policy::__create::<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2>())
                    .cast::<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_11(
        &self,
        __f: Ptr<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_isolate_2);
        self.m().__policy =
            __policy::__create::<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2>())
                    .cast::<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_12(
        &self,
        __f: Ptr<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_isolate_3);
        self.m().__policy =
            __policy::__create::<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2>())
                    .cast::<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_13(
        &self,
        __f: Ptr<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_isolate_4);
        self.m().__policy =
            __policy::__create::<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2>())
                    .cast::<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_14(
        &self,
        __f: Ptr<ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_isolate_5);
        self.m().__policy =
            __policy::__create::<ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(
                    size_of::<ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure>(),
                )
                .cast::<ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_9(
        &self,
        __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor_isolate_5);
        self.m().__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>>(), StdFunctionAdaptor::new_move(__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>,
                >())
                .cast::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>>(
                ),
                StdFunctionAdaptor::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_10(
        &self,
        __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor_isolate_6);
        self.m().__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>>(), StdFunctionAdaptor::new_move(__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(rt::operator_new(size_of::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>>()).cast::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>>(), StdFunctionAdaptor::new_move(__f)).cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_11(
        &self,
        __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor_isolate_7);
        self.m().__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3>,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<StdFunctionAdaptor<
                    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
                >>(),
                StdFunctionAdaptor::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() =
                rt::new_at(
                    rt::operator_new(size_of::<
                        StdFunctionAdaptor<
                            ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
                        >,
                    >())
                    .cast::<StdFunctionAdaptor<
                        ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
                    >>(),
                    StdFunctionAdaptor::new_move(__f),
                )
                .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_12(
        &self,
        __f: Ptr<
            StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2>,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor_isolate_8);
        self.m().__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2>,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<StdFunctionAdaptor<
                    ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
                >>(),
                StdFunctionAdaptor::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    StdFunctionAdaptor<
                        ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
                    >,
                >())
                .cast::<StdFunctionAdaptor<
                    ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
                >>(),
                StdFunctionAdaptor::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor_5(
        &self,
        __f: Ptr<ActionAdaptor<function_2<*mut Isolate, MaybeLocal<Object>>>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_action_adaptor_isolate_2);
        self.m().__policy = __policy::__create::<ActionAdaptor<function_2<*mut Isolate, MaybeLocal<Object>>>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ActionAdaptor<function_2<*mut Isolate, MaybeLocal<Object>>>>(),
                ActionAdaptor::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ActionAdaptor<function_2<*mut Isolate, MaybeLocal<Object>>>>())
                    .cast::<ActionAdaptor<function_2<*mut Isolate, MaybeLocal<Object>>>>(),
                ActionAdaptor::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_113(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_96(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_157(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_76 {
    pub unsafe fn __empty_func_plain_isolate_u32(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        Self::__empty_func_6::<Isolate, _, MaybeLocal<SharedArrayBuffer>>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    #[inline]
    pub unsafe fn __call_func_shared_array_buffer(
        __buf: Ptr<__policy_storage>,
        mut __args: Ptr<Isolate>,
        mut __args_2: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        let func = (*__buf.__large()).cast::<ActionIgnoreArgsSharedArrayBuffer>();
        __invoke_r(func, __args.p(), __args_2.p())
    }

    pub unsafe fn __call_func_plain_shared_array_buffer(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        Self::__call_func_shared_array_buffer(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor_u32(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        Self::__call_func_isolate::<StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>, _>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn __call_func_plain_action_adaptor_u32(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        Self::__call_func_isolate::<ActionAdaptor_2, _>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    #[inline]
    pub unsafe fn new_102() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_isolate_u32),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_shared_array_buffer(&self, __f: Ptr<ActionIgnoreArgsSharedArrayBuffer>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_shared_array_buffer);
        self.m().__policy = __policy::__create::<ActionIgnoreArgsSharedArrayBuffer>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ActionIgnoreArgsSharedArrayBuffer>(),
                ActionIgnoreArgsSharedArrayBuffer::new_move(*__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ActionIgnoreArgsSharedArrayBuffer>())
                    .cast::<ActionIgnoreArgsSharedArrayBuffer>(),
                ActionIgnoreArgsSharedArrayBuffer::new_move(*__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_13(
        &self,
        __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor_u32);
        self.m().__policy = __policy::__create::<StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>>(), StdFunctionAdaptor::new_move(__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(rt::operator_new(size_of::<StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>>()).cast::<StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>>(), StdFunctionAdaptor::new_move(__f)).cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor_6(&self, __f: Ptr<ActionAdaptor_2>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_action_adaptor_u32);
        self.m().__policy = __policy::__create::<ActionAdaptor_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<ActionAdaptor_2>(), ActionAdaptor_2::new_move(__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ActionAdaptor_2>()).cast::<ActionAdaptor_2>(),
                ActionAdaptor_2::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_114(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_97(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_158(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Node) -> Reduction> {
    pub unsafe fn __empty_func_plain_node(p0: *const __policy_storage, p1: *mut Node) -> Reduction {
        Self::__empty_func_3::<Ptr<Node>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn __call_func_reduction(__buf: Ptr<__policy_storage>, mut __args: Ptr<Node>) -> Reduction {
        let func = (*__buf.__large())
            .cast::<StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>>();
        __invoke_r_5::<_, Ptr<Node>, _, _, _, _>(*func, __args.p())
    }

    pub unsafe fn __call_func_plain_reduction(p0: *const __policy_storage, p1: *mut Node) -> Reduction {
        Self::__call_func_reduction(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_action_adaptor_node(p0: *const __policy_storage, p1: *mut Node) -> Reduction {
        Self::__call_func_ptr::<ActionAdaptor<function_2<*mut Node, Reduction>>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_116() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_node),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduction(
        &self,
        __f: Ptr<StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_reduction);
        self.m().__policy = __policy::__create::<
            StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>>(),
                StdFunctionAdaptor::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>,
                >())
                .cast::<StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>>(),
                StdFunctionAdaptor::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor_7(&self, __f: Ptr<ActionAdaptor<function_2<*mut Node, Reduction>>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_action_adaptor_node);
        self.m().__policy = __policy::__create::<ActionAdaptor<function_2<*mut Node, Reduction>>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ActionAdaptor<function_2<*mut Node, Reduction>>>(),
                ActionAdaptor::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ActionAdaptor<function_2<*mut Node, Reduction>>>())
                    .cast::<ActionAdaptor<function_2<*mut Node, Reduction>>>(),
                ActionAdaptor::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_132(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_102(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_210(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut GCConfig)> {
    pub unsafe fn __empty_func_plain_gc_config(p0: *const __policy_storage, p1: *mut GCConfig) {
        Self::__empty_func_4::<Ptr<GCConfig>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_120() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_gc_config),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_142(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_231(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, f64)> {
    pub unsafe fn __empty_func_plain_f64(p0: *const __policy_storage, p1: f64) {
        Self::__empty_func_4(Ptr::new(p0), p1)
    }

    #[inline]
    pub unsafe fn new_121() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_f64),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_143(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }
}

impl __policy_func_103 {
    pub unsafe fn __empty_func_plain_task(
        p0: *const __policy_storage,
        p1: *mut unique_ptr<Task, default_delete<Task>>,
        p2: *const SourceLocation,
    ) {
        Self::__empty_func_5::<Ptr<unique_ptr<Task, default_delete<Task>>>, Ptr<SourceLocation>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    #[inline]
    pub unsafe fn new_124() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_task),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_146(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_239(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, usize)> {
    pub unsafe fn __empty_func_plain_usize_2(p0: *const __policy_storage, p1: usize) {
        Self::__empty_func_4(Ptr::new(p0), p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_usize(p0: *const __policy_storage, p1: usize) {
        Self::__call_func_with_arg::<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure, _, _>(Ptr::new(p0), p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_usize_2(p0: *const __policy_storage, p1: usize) {
        Self::__call_func_with_arg::<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2, _, _>(Ptr::new(p0), p1)
    }

    #[inline]
    pub unsafe fn new_126() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_usize_2),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_55(
        &self,
        __f: Ptr<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_usize);
        self.m().__policy = __policy::__create::<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure>())
                    .cast::<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_56(
        &self,
        __f: Ptr<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_usize_2);
        self.m().__policy = __policy::__create::<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2>())
                    .cast::<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_149(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_242(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Node)> {
    pub unsafe fn __empty_func_plain_node_2(p0: *const __policy_storage, p1: *mut Node) {
        Self::__empty_func_4::<Ptr<Node>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_135() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_node_2),
            __policy: __policy::__create_empty_2(),
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut Node)> {
    pub unsafe fn __empty_func_plain_node_node(p0: *const __policy_storage, p1: *mut Node, p2: *mut Node) {
        Self::__empty_func_5::<Ptr<Node>, Ptr<Node>>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn new_136() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_node_node),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_162(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_290(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_119 {
    pub unsafe fn __empty_func_plain_node_node_node(
        p0: *const __policy_storage,
        p1: *mut Node,
        p2: *mut Node,
        p3: *mut Node,
        p4: *mut Node,
    ) {
        Self::__empty_func_7::<Ptr<Node>>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4))
    }

    #[inline]
    pub unsafe fn new_137() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_node_node_node),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_164(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_292(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_2 {
    pub unsafe fn __call_func_plain_closure_fuzz_binop_op(
        p0: *const __policy_storage,
        p1: *const vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
    ) -> bool {
        Self::__call_func_with_arg_3::<Closure, Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, _, _, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    #[inline]
    pub unsafe fn construct_from_closure(&self, __f: Ptr<Closure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_closure_fuzz_binop_op);
        self.m().__policy = __policy::__create::<Closure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<Closure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<Closure>());
        }
    }

    #[inline]
    pub unsafe fn new_copy_2(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_8(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Flags<i32, i32, i32>) -> bool> {
    pub unsafe fn __call_func_plain_arbitrary_flags_closure(
        p0: *const __policy_storage,
        p1: *const Flags<i32, i32, i32>,
    ) -> bool {
        Self::__call_func_with_arg_3::<ArbitraryFlagsClosure, _, _, _, _>(Ptr::new(p0), *p1)
    }

    #[inline]
    pub unsafe fn construct_from_arbitrary_flags_closure(&self, __f: Ptr<ArbitraryFlagsClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_arbitrary_flags_closure);
        self.m().__policy = __policy::__create::<ArbitraryFlagsClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<ArbitraryFlagsClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<ArbitraryFlagsClosure>());
        }
    }

    #[inline]
    pub unsafe fn new_copy_3(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_2(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_9(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Graph) -> bool> {
    pub unsafe fn __call_func_plain_test_body_closure_graph(p0: *const __policy_storage, p1: *const Graph) -> bool {
        Self::__call_func_with_arg_3::<
            RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure,
            Ptr<Graph>,
            _,
            _,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_fn_graph(p0: *const __policy_storage, p1: *const Graph) -> bool {
        Self::__call_func_with_arg_fn::<Ptr<Graph>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        &self,
        __f: Ptr<RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_graph);
        self.m().__policy =
            __policy::__create::<RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure>();
        } else {
            *self.__buf.__large().m() =
                rt::operator_new(size_of::<RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_fn_2(&self, __f: Option<unsafe fn(*const Graph) -> bool>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null_fn::<*const Graph>(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fn_graph);
        self.m().__policy = __policy::__create::<Option<unsafe fn(*const Graph) -> bool>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<Option<unsafe fn(*const Graph) -> bool>>(), __f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(*const Graph) -> bool>>())
                    .cast::<Option<unsafe fn(*const Graph) -> bool>>(),
                __f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_4(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_3(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_11(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, i32, i32) -> i32> {
    pub unsafe fn __call_func_plain_fn_i32(p0: *const __policy_storage, p1: i32, p2: i32) -> i32 {
        Self::__call_func_with_2_args_4::<Option<unsafe fn(i32, i32) -> i32>>(Ptr::new(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn construct_from_fn_5(&self, __f: Option<unsafe fn(i32, i32) -> i32>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null_fn_2::<i32, i32, i32>(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fn_i32);
        self.m().__policy = __policy::__create::<Option<unsafe fn(i32, i32) -> i32>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<Option<unsafe fn(i32, i32) -> i32>>(), __f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(i32, i32) -> i32>>())
                    .cast::<Option<unsafe fn(i32, i32) -> i32>>(),
                __f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_36(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_8 {
    pub unsafe fn __call_func_plain_run_wasm_i32_shr_u_on_different_registers_closure(
        p0: *const __policy_storage,
        p1: i32,
        p2: i32,
        p3: *mut bool,
    ) -> i32 {
        Self::__call_func_with_3_args::<RunWasmI32ShrUOnDifferentRegistersClosure, _, _, Ptr<bool>>(
            Ptr::new(p0),
            p1,
            p2,
            Ptr::new(p3),
        )
    }

    pub unsafe fn __call_func_plain_run_wasm_i32_div_u_on_different_registers_closure(
        p0: *const __policy_storage,
        p1: i32,
        p2: i32,
        p3: *mut bool,
    ) -> i32 {
        Self::__call_func_with_3_args::<RunWasmI32DivUOnDifferentRegistersClosure, _, _, Ptr<bool>>(
            Ptr::new(p0),
            p1,
            p2,
            Ptr::new(p3),
        )
    }

    pub unsafe fn __call_func_plain_run_wasm_i32_rem_u_on_different_registers_closure(
        p0: *const __policy_storage,
        p1: i32,
        p2: i32,
        p3: *mut bool,
    ) -> i32 {
        Self::__call_func_with_3_args::<RunWasmI32RemUOnDifferentRegistersClosure, _, _, Ptr<bool>>(
            Ptr::new(p0),
            p1,
            p2,
            Ptr::new(p3),
        )
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i32_shr_u_on_different_registers_closure(
        &self,
        __f: Ptr<RunWasmI32ShrUOnDifferentRegistersClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_run_wasm_i32_shr_u_on_different_registers_closure);
        self.m().__policy = __policy::__create::<RunWasmI32ShrUOnDifferentRegistersClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<RunWasmI32ShrUOnDifferentRegistersClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<RunWasmI32ShrUOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i32_div_u_on_different_registers_closure(
        &self,
        __f: Ptr<RunWasmI32DivUOnDifferentRegistersClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_run_wasm_i32_div_u_on_different_registers_closure);
        self.m().__policy = __policy::__create::<RunWasmI32DivUOnDifferentRegistersClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<RunWasmI32DivUOnDifferentRegistersClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<RunWasmI32DivUOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i32_rem_u_on_different_registers_closure(
        &self,
        __f: Ptr<RunWasmI32RemUOnDifferentRegistersClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_run_wasm_i32_rem_u_on_different_registers_closure);
        self.m().__policy = __policy::__create::<RunWasmI32RemUOnDifferentRegistersClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<RunWasmI32RemUOnDifferentRegistersClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<RunWasmI32RemUOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_37(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_9 {
    pub unsafe fn __call_func_plain_run_wasm_i64_shr_u_on_different_registers_closure(
        p0: *const __policy_storage,
        p1: isize,
        p2: isize,
        p3: *mut bool,
    ) -> isize {
        Self::__call_func_with_3_args::<RunWasmI64ShrUOnDifferentRegistersClosure, _, _, Ptr<bool>>(
            Ptr::new(p0),
            p1,
            p2,
            Ptr::new(p3),
        )
    }

    pub unsafe fn __call_func_plain_run_wasm_i64_div_u_on_different_registers_closure(
        p0: *const __policy_storage,
        p1: isize,
        p2: isize,
        p3: *mut bool,
    ) -> isize {
        Self::__call_func_with_3_args::<RunWasmI64DivUOnDifferentRegistersClosure, _, _, Ptr<bool>>(
            Ptr::new(p0),
            p1,
            p2,
            Ptr::new(p3),
        )
    }

    pub unsafe fn __call_func_plain_run_wasm_i64_rem_u_on_different_registers_closure(
        p0: *const __policy_storage,
        p1: isize,
        p2: isize,
        p3: *mut bool,
    ) -> isize {
        Self::__call_func_with_3_args::<RunWasmI64RemUOnDifferentRegistersClosure, _, _, Ptr<bool>>(
            Ptr::new(p0),
            p1,
            p2,
            Ptr::new(p3),
        )
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i64_shr_u_on_different_registers_closure(
        &self,
        __f: Ptr<RunWasmI64ShrUOnDifferentRegistersClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_run_wasm_i64_shr_u_on_different_registers_closure);
        self.m().__policy = __policy::__create::<RunWasmI64ShrUOnDifferentRegistersClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<RunWasmI64ShrUOnDifferentRegistersClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<RunWasmI64ShrUOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i64_div_u_on_different_registers_closure(
        &self,
        __f: Ptr<RunWasmI64DivUOnDifferentRegistersClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_run_wasm_i64_div_u_on_different_registers_closure);
        self.m().__policy = __policy::__create::<RunWasmI64DivUOnDifferentRegistersClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<RunWasmI64DivUOnDifferentRegistersClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<RunWasmI64DivUOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i64_rem_u_on_different_registers_closure(
        &self,
        __f: Ptr<RunWasmI64RemUOnDifferentRegistersClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_run_wasm_i64_rem_u_on_different_registers_closure);
        self.m().__policy = __policy::__create::<RunWasmI64RemUOnDifferentRegistersClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<RunWasmI64RemUOnDifferentRegistersClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<RunWasmI64RemUOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_41(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, i16, i16) -> i16> {
    pub unsafe fn __call_func_plain_fn_i16(p0: *const __policy_storage, p1: i16, p2: i16) -> i16 {
        Self::__call_func_with_2_args_4::<Option<unsafe fn(i16, i16) -> i16>>(Ptr::new(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn construct_from_fn_6(&self, __f: Option<unsafe fn(i16, i16) -> i16>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null_fn_2::<i16, i16, i16>(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fn_i16);
        self.m().__policy = __policy::__create::<Option<unsafe fn(i16, i16) -> i16>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<Option<unsafe fn(i16, i16) -> i16>>(), __f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(i16, i16) -> i16>>())
                    .cast::<Option<unsafe fn(i16, i16) -> i16>>(),
                __f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_42(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, u32, u32) -> u32> {
    pub unsafe fn __call_func_plain_u32(p0: *const __policy_storage, p1: u32, p2: u32) -> u32 {
        Self::__call_func_with_2_args_4::<plus<u32>>(Ptr::new(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn construct_from_u32(&self, __f: plus<u32>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_u32);
        self.m().__policy = __policy::__create::<plus<u32>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<plus<u32>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<plus<u32>>());
        }
    }

    #[inline]
    pub unsafe fn destroy_151(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> usize> {
    pub unsafe fn __call_func_plain_usize_once_impl(p0: *const __policy_storage) -> usize {
        Self::__call_func_11::<StdFunctionAdaptor<OnceImpl<i32, usize>>>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_usize_impl(p0: *const __policy_storage) -> usize {
        Self::__call_func_11::<ReturnActionImpl<i32, usize>>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_action_adaptor(p0: *const __policy_storage) -> usize {
        Self::__call_func_11::<ActionAdaptor<function_3<usize>>>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_usize_once_impl(&self, __f: Ptr<StdFunctionAdaptor<OnceImpl<i32, usize>>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_usize_once_impl);
        self.m().__policy = __policy::__create::<StdFunctionAdaptor<OnceImpl<i32, usize>>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<StdFunctionAdaptor<OnceImpl<i32, usize>>>(),
                StdFunctionAdaptor::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<StdFunctionAdaptor<OnceImpl<i32, usize>>>())
                    .cast::<StdFunctionAdaptor<OnceImpl<i32, usize>>>(),
                StdFunctionAdaptor::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_usize_impl(&self, __f: Ptr<ReturnActionImpl<i32, usize>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_usize_impl);
        self.m().__policy = __policy::__create::<ReturnActionImpl<i32, usize>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<ReturnActionImpl<i32, usize>>(), ReturnActionImpl::new_move(*__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ReturnActionImpl<i32, usize>>()).cast::<ReturnActionImpl<i32, usize>>(),
                ReturnActionImpl::new_move(*__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor_2(&self, __f: Ptr<ActionAdaptor<function_3<usize>>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_action_adaptor);
        self.m().__policy = __policy::__create::<ActionAdaptor<function_3<usize>>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<ActionAdaptor<function_3<usize>>>(), ActionAdaptor::new_move(__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ActionAdaptor<function_3<usize>>>())
                    .cast::<ActionAdaptor<function_3<usize>>>(),
                ActionAdaptor::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_move_93(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, u16, u16) -> u16> {
    pub unsafe fn __call_func_plain_u16(p0: *const __policy_storage, p1: u16, p2: u16) -> u16 {
        Self::__call_func_with_2_args_4::<plus<u16>>(Ptr::new(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn construct_from_u16(&self, __f: plus<u16>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_u16);
        self.m().__policy = __policy::__create::<plus<u16>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<plus<u16>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<plus<u16>>());
        }
    }

    #[inline]
    pub unsafe fn destroy_154(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<BoolT>> {
    pub unsafe fn __call_func_plain_logical_any_closure_2(p0: *const __policy_storage) -> TNode<BoolT> {
        Self::__call_func_4::<LogicalAnyClosureTestBodyClosure, (), ()>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_logical_any_closure_3(p0: *const __policy_storage) -> TNode<BoolT> {
        Self::__call_func_3::<LogicalAnyClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_logical_any_closure(p0: *const __policy_storage) -> TNode<BoolT> {
        Self::__call_func_4::<LogicalAnyClosureBoolT, (), ()>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_logical_any_closure_2(&self, __f: Ptr<LogicalAnyClosureBoolT>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_logical_any_closure);
        self.m().__policy = __policy::__create::<LogicalAnyClosureBoolT>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<LogicalAnyClosureBoolT>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<LogicalAnyClosureBoolT>()).cast::<LogicalAnyClosureBoolT>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_logical_any_closure(&self, __f: Ptr<LogicalAnyClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_logical_any_closure_3);
        self.m().__policy = __policy::__create::<LogicalAnyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<LogicalAnyClosure>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<LogicalAnyClosure>()).cast::<LogicalAnyClosure>(), *__f).cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_logical_any_closure_3(&self, __f: Ptr<LogicalAnyClosureTestBodyClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_logical_any_closure_2);
        self.m().__policy = __policy::__create::<LogicalAnyClosureTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<LogicalAnyClosureTestBodyClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<LogicalAnyClosureTestBodyClosure>())
                    .cast::<LogicalAnyClosureTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Zone) -> *mut CallDescriptor> {
    pub unsafe fn __call_func_plain_code_assembler_tester_closure_zone_3(
        p0: *const __policy_storage,
        p1: *mut Zone,
    ) -> *mut CallDescriptor {
        Self::__call_func_with_arg_3::<CodeAssemblerTesterClosure_3, Ptr<Zone>, _, _, _>(Ptr::new(p0), Ptr::new(p1))
            .raw()
    }

    #[inline]
    pub unsafe fn construct_from_code_assembler_tester_closure_3(&self, __f: Ptr<CodeAssemblerTesterClosure_3>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_code_assembler_tester_closure_zone_3);
        self.m().__policy = __policy::__create::<CodeAssemblerTesterClosure_3>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeAssemblerTesterClosure_3>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeAssemblerTesterClosure_3>()).cast::<CodeAssemblerTesterClosure_3>(),
                *__f,
            )
            .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Node, *const ObservableNodeState) -> i32> {
    pub unsafe fn __call_func_plain_operator_change_closure_observable_node_state(
        p0: *const __policy_storage,
        p1: *const Node,
        p2: *const ObservableNodeState,
    ) -> i32 {
        Self::__call_func_with_2_args::<
            TestSloppyEqualityFactoryOperatorChangeClosure_2,
            Ptr<Node>,
            Ptr<ObservableNodeState>,
            _,
            _,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2)) as i32
    }

    #[inline]
    pub unsafe fn construct_from_operator_change_closure(
        &self,
        __f: Ptr<TestSloppyEqualityFactoryOperatorChangeClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_operator_change_closure_observable_node_state);
        self.m().__policy = __policy::__create::<TestSloppyEqualityFactoryOperatorChangeClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<TestSloppyEqualityFactoryOperatorChangeClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<TestSloppyEqualityFactoryOperatorChangeClosure_2>())
                    .cast::<TestSloppyEqualityFactoryOperatorChangeClosure_2>(),
                *__f,
            )
            .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> {
    pub unsafe fn __call_func_plain_reduce_new_array_closure(p0: *const __policy_storage) -> V<Word32> {
        Self::__call_func_4::<
            ReduceNewArrayClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
            List1,
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
        >(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_reduce_double_array_min_max_closure(p0: *const __policy_storage) -> V<Word32> {
        Self::__call_func_4::<
            ReduceDoubleArrayMinMaxClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
            List1,
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
        >(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_create_substring_closure_2(p0: *const __policy_storage) -> V<Word32> {
        Self::__call_func_4::<
            MachineLoweringReducerCreateSubstringClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
            List1,
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
        >(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_create_substring_closure_3(p0: *const __policy_storage) -> V<Word32> {
        Self::__call_func_4::<
            MachineLoweringReducerCreateSubstringClosure_2<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
            List1,
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
        >(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_reduce_string_locale_compare_intl_closure_2(
        p0: *const __policy_storage,
    ) -> V<Word32> {
        Self::__call_func_4::<
            ReduceStringLocaleCompareIntlClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
            List1,
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
        >(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_body_closure(p0: *const __policy_storage) -> V<Word32> {
        Self::__call_func_4::<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance, (), ()>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_2(p0: *const __policy_storage) -> V<Word32> {
        Self::__call_func_4::<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance, (), ()>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_3(p0: *const __policy_storage) -> V<Word32> {
        Self::__call_func_4::<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance, (), ()>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_4(p0: *const __policy_storage) -> V<Word32> {
        Self::__call_func_4::<
            LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance,
            (),
            (),
        >(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_reduce_new_array_closure(
        &self,
        __f: Ptr<
            ReduceNewArrayClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_reduce_new_array_closure);
        self.m().__policy = __policy::__create::<
            ReduceNewArrayClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ReduceNewArrayClosure<
                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                    AssemblerMachineLoweringReducer,
                >>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    ReduceNewArrayClosure<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                        AssemblerMachineLoweringReducer,
                    >,
                >())
                .cast::<ReduceNewArrayClosure<
                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                    AssemblerMachineLoweringReducer,
                >>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_double_array_min_max_closure(
        &self,
        __f: Ptr<
            ReduceDoubleArrayMinMaxClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_reduce_double_array_min_max_closure);
        self.m().__policy = __policy::__create::<
            ReduceDoubleArrayMinMaxClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ReduceDoubleArrayMinMaxClosure<
                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                    AssemblerMachineLoweringReducer,
                >>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    ReduceDoubleArrayMinMaxClosure<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                        AssemblerMachineLoweringReducer,
                    >,
                >())
                .cast::<ReduceDoubleArrayMinMaxClosure<
                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                    AssemblerMachineLoweringReducer,
                >>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_create_substring_closure(
        &self,
        __f: Ptr<
            MachineLoweringReducerCreateSubstringClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_create_substring_closure_2);
        self.m().__policy = __policy::__create::<
            MachineLoweringReducerCreateSubstringClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<MachineLoweringReducerCreateSubstringClosure<
                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                    AssemblerMachineLoweringReducer,
                >>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    MachineLoweringReducerCreateSubstringClosure<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                        AssemblerMachineLoweringReducer,
                    >,
                >())
                .cast::<MachineLoweringReducerCreateSubstringClosure<
                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                    AssemblerMachineLoweringReducer,
                >>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_create_substring_closure_3(
        &self,
        __f: Ptr<
            MachineLoweringReducerCreateSubstringClosure_2<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_create_substring_closure_3);
        self.m().__policy = __policy::__create::<
            MachineLoweringReducerCreateSubstringClosure_2<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<MachineLoweringReducerCreateSubstringClosure_2<
                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                    AssemblerMachineLoweringReducer,
                >>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    MachineLoweringReducerCreateSubstringClosure_2<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                        AssemblerMachineLoweringReducer,
                    >,
                >())
                .cast::<MachineLoweringReducerCreateSubstringClosure_2<
                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                    AssemblerMachineLoweringReducer,
                >>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_locale_compare_intl_closure(
        &self,
        __f: Ptr<
            ReduceStringLocaleCompareIntlClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_reduce_string_locale_compare_intl_closure_2);
        self.m().__policy = __policy::__create::<
            ReduceStringLocaleCompareIntlClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ReduceStringLocaleCompareIntlClosure<
                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                    AssemblerMachineLoweringReducer,
                >>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    ReduceStringLocaleCompareIntlClosure<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                        AssemblerMachineLoweringReducer,
                    >,
                >())
                .cast::<ReduceStringLocaleCompareIntlClosure<
                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                    AssemblerMachineLoweringReducer,
                >>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_15(
        &self,
        __f: Ptr<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure);
        self.m().__policy =
            __policy::__create::<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance,
                >())
                .cast::<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_16(
        &self,
        __f: Ptr<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_2);
        self.m().__policy =
            __policy::__create::<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance,
                >())
                .cast::<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_17(
        &self,
        __f: Ptr<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_3);
        self.m().__policy =
            __policy::__create::<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance,
                >())
                .cast::<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_18(
        &self,
        __f: Ptr<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_4);
        self.m().__policy = __policy::__create::<
            LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance,
                >())
                .cast::<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance>(),
                *__f,
            )
            .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage)> {
    pub unsafe fn __call_func_plain_test_body_closure_5(p0: *const __policy_storage) {
        Self::__call_func_2::<MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_body_closure_6(p0: *const __policy_storage) {
        Self::__call_func_2::<MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_body_closure_7(p0: *const __policy_storage) {
        Self::__call_func_2::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_body_closure_8(p0: *const __policy_storage) {
        Self::__call_func_2::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_body_closure_9(p0: *const __policy_storage) {
        Self::__call_func_2::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_body_closure_10(p0: *const __policy_storage) {
        Self::__call_func_7(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_body_closure_11(p0: *const __policy_storage) {
        Self::__call_func_7(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_body_closure_12(p0: *const __policy_storage) {
        Self::__call_func_2::<MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_body_closure_13(p0: *const __policy_storage) {
        Self::__call_func_7(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_body_closure_14(p0: *const __policy_storage) {
        Self::__call_func_5::<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_body_closure_15(p0: *const __policy_storage) {
        Self::__call_func_2::<CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_set_time_and_wake_up_runner_closure(p0: *const __policy_storage) {
        Self::__call_func_7(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_body_closure_16(p0: *const __policy_storage) {
        Self::__call_func_2::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure>(Ptr::new(
            p0,
        ))
    }

    pub unsafe fn __call_func_plain_test_body_closure_17(p0: *const __policy_storage) {
        Self::__call_func_2::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_18(p0: *const __policy_storage) {
        Self::__call_func_2::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_19(p0: *const __policy_storage) {
        Self::__call_func_2::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure>(Ptr::new(
            p0,
        ))
    }

    pub unsafe fn __call_func_plain_test_body_closure_20(p0: *const __policy_storage) {
        Self::__call_func_2::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_21(p0: *const __policy_storage) {
        Self::__call_func_2::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_22(p0: *const __policy_storage) {
        Self::__call_func_2::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_body_closure_23(p0: *const __policy_storage) {
        Self::__call_func_2::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2>(Ptr::new(
            p0,
        ))
    }

    pub unsafe fn __call_func_plain_test_body_closure_24(p0: *const __policy_storage) {
        Self::__call_func_2::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3>(Ptr::new(
            p0,
        ))
    }

    pub unsafe fn __call_func_plain_test_body_closure_25(p0: *const __policy_storage) {
        Self::__call_func_5::<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_26(p0: *const __policy_storage) {
        Self::__call_func_2::<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure_2>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_27(p0: *const __policy_storage) {
        Self::__call_func_5::<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_28(p0: *const __policy_storage) {
        Self::__call_func_2::<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure_2>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_29(p0: *const __policy_storage) {
        Self::__call_func_2::<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_30(p0: *const __policy_storage) {
        Self::__call_func_2::<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure_2>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_31(p0: *const __policy_storage) {
        Self::__call_func_5::<DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestTestBodyClosure>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn __call_func_plain_run_closure(p0: *const __policy_storage) {
        Self::__call_func_2::<PostingThreadRunClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_body_closure_32(p0: *const __policy_storage) {
        Self::__call_func_2::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_body_closure_33(p0: *const __policy_storage) {
        Self::__call_func_2::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_body_closure_34(p0: *const __policy_storage) {
        Self::__call_func_2::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_body_closure_35(p0: *const __policy_storage) {
        Self::__call_func_5::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_36(p0: *const __policy_storage) {
        Self::__call_func_5::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_37(p0: *const __policy_storage) {
        Self::__call_func_5::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_38(p0: *const __policy_storage) {
        Self::__call_func_5::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_39(p0: *const __policy_storage) {
        Self::__call_func_5::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn __call_func_plain_break_point_closure(p0: *const __policy_storage) {
        Self::__call_func_7(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_body_closure_40(p0: *const __policy_storage) {
        Self::__call_func_2::<GTestTestAdaptorTestBodyClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_configuration_closure(p0: *const __policy_storage) {
        Self::__call_func_7(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor(p0: *const __policy_storage) {
        Self::__call_func_14::<StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn __call_func_plain_action_adaptor_2(p0: *const __policy_storage) {
        Self::__call_func_14::<ActionAdaptor<function_6>>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_19(
        &self,
        __f: Ptr<MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_5);
        self.m().__policy = __policy::__create::<MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure>())
                    .cast::<MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_20(
        &self,
        __f: Ptr<MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_6);
        self.m().__policy = __policy::__create::<MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure>())
                    .cast::<MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_21(
        &self,
        __f: Ptr<MicrotaskQueueTestBufferGrowthTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_7);
        self.m().__policy = __policy::__create::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure>())
                    .cast::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_22(
        &self,
        __f: Ptr<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_8);
        self.m().__policy = __policy::__create::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2>())
                    .cast::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_23(
        &self,
        __f: Ptr<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_9);
        self.m().__policy = __policy::__create::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3>())
                    .cast::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_24(&self, __f: Ptr<MicrotaskQueueTestVisitRootTestTestBodyClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_10);
        self.m().__policy = __policy::__create::<MicrotaskQueueTestVisitRootTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<MicrotaskQueueTestVisitRootTestTestBodyClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<MicrotaskQueueTestVisitRootTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_25(
        &self,
        __f: Ptr<MicrotaskQueueTestVisitRootTestTestBodyClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_11);
        self.m().__policy = __policy::__create::<MicrotaskQueueTestVisitRootTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<MicrotaskQueueTestVisitRootTestTestBodyClosure_2>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<MicrotaskQueueTestVisitRootTestTestBodyClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_26(
        &self,
        __f: Ptr<MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_12);
        self.m().__policy = __policy::__create::<MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure>())
                    .cast::<MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_27(
        &self,
        __f: Ptr<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_13);
        self.m().__policy =
            __policy::__create::<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            self.__buf
                .__small
                .p()
                .cast::<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure>()
                .construct_move(__f);
        } else {
            let p = rt::operator_new(size_of::<
                CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure,
            >())
            .cast::<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure>();
            p.construct_move(__f);
            *self.__buf.__large().m() = p.cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_28(
        &self,
        __f: Ptr<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_14);
        self.m().__policy =
            __policy::__create::<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            self.__buf
                .__small
                .p()
                .cast::<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>()
                .construct_move(__f);
        } else {
            let p = rt::operator_new(size_of::<
                CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure,
            >())
            .cast::<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>();
            p.construct_move(__f);
            *self.__buf.__large().m() = p.cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_29(
        &self,
        __f: Ptr<CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_15);
        self.m().__policy = __policy::__create::<CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure>())
                    .cast::<CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_set_time_and_wake_up_runner_closure(&self, __f: Ptr<SetTimeAndWakeUpRunnerClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_set_time_and_wake_up_runner_closure);
        self.m().__policy = __policy::__create::<SetTimeAndWakeUpRunnerClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<SetTimeAndWakeUpRunnerClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<SetTimeAndWakeUpRunnerClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_30(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_16);
        self.m().__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure,
                >())
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_31(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_17);
        self.m().__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2,
                >())
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_32(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_18);
        self.m().__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3,
                >())
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_33(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_19);
        self.m().__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure,
                >())
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_34(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_20);
        self.m().__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2,
                >())
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_35(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_21);
        self.m().__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3,
                >())
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_36(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_22);
        self.m().__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(
                    size_of::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure>(),
                )
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_37(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_23);
        self.m().__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2,
                >())
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_38(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_24);
        self.m().__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3,
                >())
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_39(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_25);
        self.m().__policy = __policy::__create::<
            DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure,
                >())
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_40(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_26);
        self.m().__policy = __policy::__create::<
            DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure_2,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure_2,
                >())
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_41(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_27);
        self.m().__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure,
                >())
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_42(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_28);
        self.m().__policy = __policy::__create::<
            DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure_2,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure_2,
                >())
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_43(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_29);
        self.m().__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure,
                >())
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_44(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_30);
        self.m().__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure_2,
                >())
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_45(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_31);
        self.m().__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestTestBodyClosure,
                >())
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_closure_5(&self, __f: Ptr<PostingThreadRunClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_run_closure);
        self.m().__policy = __policy::__create::<PostingThreadRunClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<PostingThreadRunClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<PostingThreadRunClosure>()).cast::<PostingThreadRunClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_46(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_32);
        self.m().__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure>())
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_47(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_33);
        self.m().__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2>())
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_48(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_34);
        self.m().__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3>())
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_49(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_35);
        self.m().__policy = __policy::__create::<
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure,
                >())
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_50(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_36);
        self.m().__policy = __policy::__create::<
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2,
                >())
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_51(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_37);
        self.m().__policy = __policy::__create::<
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3,
                >())
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_52(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_38);
        self.m().__policy = __policy::__create::<
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4,
                >())
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_53(
        &self,
        __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_39);
        self.m().__policy = __policy::__create::<
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5,
                >())
                .cast::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_break_point_closure(&self, __f: Ptr<BreakPointClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_break_point_closure);
        self.m().__policy = __policy::__create::<BreakPointClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<BreakPointClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<BreakPointClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_54(&self, __f: Ptr<GTestTestAdaptorTestBodyClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_40);
        self.m().__policy = __policy::__create::<GTestTestAdaptorTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<GTestTestAdaptorTestBodyClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<GTestTestAdaptorTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_configuration_closure(&self, __f: Ptr<ConfigurationClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_configuration_closure);
        self.m().__policy = __policy::__create::<ConfigurationClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<ConfigurationClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<ConfigurationClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_14(
        &self,
        __f: Ptr<StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor);
        self.m().__policy =
            __policy::__create::<StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>>(),
                StdFunctionAdaptor::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>,
                >())
                .cast::<StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>>(),
                StdFunctionAdaptor::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor_8(&self, __f: Ptr<ActionAdaptor<function_6>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_action_adaptor_2);
        self.m().__policy = __policy::__create::<ActionAdaptor<function_6>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<ActionAdaptor<function_6>>(), ActionAdaptor::new_move(__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ActionAdaptor<function_6>>()).cast::<ActionAdaptor<function_6>>(),
                ActionAdaptor::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn assign_move_fn_3(&self, __f: Ptr<Self>) -> Ptr<Self> {
        self.assign_90(Ptr::null());
        self.m().__buf = __f.__buf;
        self.m().__func = __f.__func;
        self.m().__policy = __f.__policy;
        __f.m().__policy = __policy::__create_empty_2();
        __f.m().__func = None;
        self.p()
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)> {
    pub unsafe fn __call_func_plain_run_stream_test_more_functions_can_be_serialized_callback_closure(
        p0: *const __policy_storage,
        p1: *const shared_ptr<NativeModule>,
    ) {
        Self::__call_func_with_arg::<
            RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure,
            _,
            Ptr<shared_ptr<NativeModule>>,
        >(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_run_stream_test_more_functions_can_be_serialized_callback_with_timeout_closure(
        p0: *const __policy_storage,
        p1: *const shared_ptr<NativeModule>,
    ) {
        Self::__call_func_with_arg::<
            RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure,
            _,
            Ptr<shared_ptr<NativeModule>>,
        >(Ptr::new(p0), *p1)
    }

    #[inline]
    pub unsafe fn construct_from_run_stream_test_more_functions_can_be_serialized_callback_closure(
        &self,
        __f: Ptr<RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func =
            Some(Self::__call_func_plain_run_stream_test_more_functions_can_be_serialized_callback_closure);
        self.m().__policy = __policy::__create::<RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure>())
                    .cast::<RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_stream_test_more_functions_can_be_serialized_callback_with_timeout_closure(
        &self,
        __f: Ptr<RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(
            Self::__call_func_plain_run_stream_test_more_functions_can_be_serialized_callback_with_timeout_closure,
        );
        self.m().__policy = __policy::__create::<RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure>())
                    .cast::<RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure>(),
                *__f,
            )
            .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Node)> {
    pub unsafe fn __call_func_plain_speculative_number_equal_closure(p0: *const __policy_storage, p1: *const Node) {
        Self::__call_func_with_arg::<SpeculativeNumberEqualClosure, Ptr<Node>, _>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_js_equal_closure(p0: *const __policy_storage, p1: *const Node) {
        Self::__call_func_with_arg::<JSEqualClosure, Ptr<Node>, _>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_operator_change_closure(p0: *const __policy_storage, p1: *const Node) {
        Self::__call_func_with_arg::<TestSloppyEqualityFactoryOperatorChangeClosure, Ptr<Node>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    #[inline]
    pub unsafe fn construct_from_speculative_number_equal_closure(&self, __f: Ptr<SpeculativeNumberEqualClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_speculative_number_equal_closure);
        self.m().__policy = __policy::__create::<SpeculativeNumberEqualClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<SpeculativeNumberEqualClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<SpeculativeNumberEqualClosure>()).cast::<SpeculativeNumberEqualClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_js_equal_closure(&self, __f: Ptr<JSEqualClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_js_equal_closure);
        self.m().__policy = __policy::__create::<JSEqualClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<JSEqualClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<JSEqualClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_operator_change_closure_2(
        &self,
        __f: Ptr<TestSloppyEqualityFactoryOperatorChangeClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_operator_change_closure);
        self.m().__policy = __policy::__create::<TestSloppyEqualityFactoryOperatorChangeClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<TestSloppyEqualityFactoryOperatorChangeClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<TestSloppyEqualityFactoryOperatorChangeClosure>())
                    .cast::<TestSloppyEqualityFactoryOperatorChangeClosure>(),
                *__f,
            )
            .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Graph)> {
    pub unsafe fn __call_func_plain_ts_simd256_verify_scope_closure(p0: *const __policy_storage, p1: *const Graph) {
        Self::__call_func_with_arg_2::<TSSimd256VerifyScopeClosure, Ptr<Graph>, _, _>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn construct_from_ts_simd256_verify_scope_closure(&self, __f: Ptr<TSSimd256VerifyScopeClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_ts_simd256_verify_scope_closure);
        self.m().__policy = __policy::__create::<TSSimd256VerifyScopeClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<TSSimd256VerifyScopeClosure>(),
                TSSimd256VerifyScopeClosure::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<TSSimd256VerifyScopeClosure>()).cast::<TSSimd256VerifyScopeClosure>(),
                TSSimd256VerifyScopeClosure::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_140(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_229(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut shared_ptr<NativeModule>)> {
    pub unsafe fn __call_func_plain_test_module_sharing_between_isolates_closure(
        p0: *const __policy_storage,
        p1: *mut shared_ptr<NativeModule>,
    ) {
        Self::__call_func_with_arg::<
            TestModuleSharingBetweenIsolatesClosure,
            Ptr<shared_ptr<NativeModule>>,
            shared_ptr<NativeModule>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn construct_from_test_module_sharing_between_isolates_closure(
        &self,
        __f: Ptr<TestModuleSharingBetweenIsolatesClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_module_sharing_between_isolates_closure);
        self.m().__policy = __policy::__create::<TestModuleSharingBetweenIsolatesClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<TestModuleSharingBetweenIsolatesClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<TestModuleSharingBetweenIsolatesClosure>())
                    .cast::<TestModuleSharingBetweenIsolatesClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_move_109(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_237(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut CompiledWasmModule)> {
    pub unsafe fn __call_func_plain_wasm_streaming_more_functions_can_be_serialized_callback_closure(
        p0: *const __policy_storage,
        p1: *mut CompiledWasmModule,
    ) {
        Self::__call_func_with_arg::<WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure, Ptr<CompiledWasmModule>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    #[inline]
    pub unsafe fn construct_from_wasm_streaming_more_functions_can_be_serialized_callback_closure(
        &self,
        __f: Ptr<WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func =
            Some(Self::__call_func_plain_wasm_streaming_more_functions_can_be_serialized_callback_closure);
        self.m().__policy = __policy::__create::<WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure>();
        } else {
            *self.__buf.__large().m() =
                rt::operator_new(size_of::<WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure>());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, GCType, GCCallbackFlags)> {
    pub unsafe fn __call_func_plain_test_body_closure_isolate_gc_type(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: GCType,
        p3: GCCallbackFlags,
    ) {
        Self::__call_func_with_3_args_3::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
            p3,
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate_gc_type_2(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: GCType,
        p3: GCCallbackFlags,
    ) {
        Self::__call_func_with_3_args_3::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
            p3,
        )
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_57(
        &self,
        __f: Ptr<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_isolate_gc_type);
        self.m().__policy = __policy::__create::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure>())
                    .cast::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_58(
        &self,
        __f: Ptr<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_isolate_gc_type_2);
        self.m().__policy = __policy::__create::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2>())
                    .cast::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_151(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_245(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, Builtin, *mut Handle_2<Code>)> {
    pub unsafe fn __call_func_plain_code_assembler_tester_closure_builtin_3(
        p0: *const __policy_storage,
        p1: Builtin,
        p2: *mut Handle_2<Code>,
    ) {
        Self::__call_func_with_2_args_2::<CodeAssemblerTesterClosure_6, _, _>(Ptr::new(p0), p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_code_assembler_tester_closure_6(&self, __f: Ptr<CodeAssemblerTesterClosure_6>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_code_assembler_tester_closure_builtin_3);
        self.m().__policy = __policy::__create::<CodeAssemblerTesterClosure_6>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeAssemblerTesterClosure_6>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeAssemblerTesterClosure_6>()).cast::<CodeAssemblerTesterClosure_6>(),
                *__f,
            )
            .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)> {
    pub unsafe fn __call_func_plain_code_assembler_tester_closure_code_assembler_state_3(
        p0: *const __policy_storage,
        p1: *mut CodeAssemblerState,
    ) {
        Self::__call_func_with_arg_closure::<CodeAssemblerState>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn construct_from_code_assembler_tester_closure_9(&self, __f: Ptr<CodeAssemblerTesterClosure_9>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_code_assembler_tester_closure_code_assembler_state_3);
        self.m().__policy = __policy::__create::<CodeAssemblerTesterClosure_9>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<CodeAssemblerTesterClosure_9>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<CodeAssemblerTesterClosure_9>());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> {
    pub unsafe fn __call_func_plain_test_allocation_closure_csa_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<TestAllocationClosure<CSATestRunner>, Ptr<TestSequence<CSATestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_simple_add_closure_csa_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<TestSimpleAddClosure<CSATestRunner>, Ptr<TestSequence<CSATestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_simple_update_closure_csa_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<TestSimpleUpdateClosure<CSATestRunner>, Ptr<TestSequence<CSATestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_simple_delete_closure_csa_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<TestSimpleDeleteClosure<CSATestRunner>, Ptr<TestSequence<CSATestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_add_at_boundaries_closure_csa_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<TestAddAtBoundariesClosure<CSATestRunner>, Ptr<TestSequence<CSATestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_update_at_boundaries_closure_csa_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<TestUpdateAtBoundariesClosure<CSATestRunner>, Ptr<TestSequence<CSATestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_delete_at_boundaries_closure_csa_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<TestDeleteAtBoundariesClosure<CSATestRunner>, Ptr<TestSequence<CSATestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_overwrite_present_at_boundaries_closure_csa_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<
            TestOverwritePresentAtBoundariesClosure<CSATestRunner>,
            Ptr<TestSequence<CSATestRunner>>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_empty_closure_csa_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<
            SharedSwissTableTestsTestEmptyClosure<CSATestRunner>,
            Ptr<TestSequence<CSATestRunner>>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_empty_closure_csa_test_runner_2(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<
            SharedSwissTableTestsTestEmptyClosure_2<CSATestRunner>,
            Ptr<TestSequence<CSATestRunner>>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_empty_closure_csa_test_runner_3(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<
            SharedSwissTableTestsTestEmptyClosure_3<CSATestRunner>,
            Ptr<TestSequence<CSATestRunner>>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_empty_closure_csa_test_runner_4(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<
            SharedSwissTableTestsTestEmptyClosure_4<CSATestRunner>,
            Ptr<TestSequence<CSATestRunner>>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_empty_closure_csa_test_runner_5(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<
            SharedSwissTableTestsTestEmptyClosure_5<CSATestRunner>,
            Ptr<TestSequence<CSATestRunner>>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_resize1_closure_csa_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<TestResize1Closure<CSATestRunner>, Ptr<TestSequence<CSATestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_resize2_closure_csa_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<TestResize2Closure<CSATestRunner>, Ptr<TestSequence<CSATestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_at_full_capacity_closure_csa_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<TestAtFullCapacityClosure<CSATestRunner>, Ptr<TestSequence<CSATestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_same_h2_closure_csa_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<TestSameH2Closure<CSATestRunner>, Ptr<TestSequence<CSATestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_re_add_same_key_closure_csa_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<TestReAddSameKeyClosure<CSATestRunner>, Ptr<TestSequence<CSATestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_beyond_initial_group_closure_csa_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<TestBeyondInitialGroupClosure<CSATestRunner>, Ptr<TestSequence<CSATestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_rehash_inplace_closure_csa_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<TestRehashInplaceClosure<CSATestRunner>, Ptr<TestSequence<CSATestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_shrink_closure_csa_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<TestShrinkClosure<CSATestRunner>, Ptr<TestSequence<CSATestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_shrink_to_initial_closure_csa_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<TestShrinkToInitialClosure<CSATestRunner>, Ptr<TestSequence<CSATestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_shrink_on_delete_closure_csa_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<CSATestRunner>,
    ) {
        Self::__call_func_with_arg::<TestShrinkOnDeleteClosure<CSATestRunner>, Ptr<TestSequence<CSATestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    #[inline]
    pub unsafe fn construct_from_test_allocation_closure(&self, __f: Ptr<TestAllocationClosure<CSATestRunner>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_allocation_closure_csa_test_runner);
        self.m().__policy = __policy::__create::<TestAllocationClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestAllocationClosure<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestAllocationClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_simple_add_closure(&self, __f: Ptr<TestSimpleAddClosure<CSATestRunner>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_simple_add_closure_csa_test_runner);
        self.m().__policy = __policy::__create::<TestSimpleAddClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestSimpleAddClosure<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestSimpleAddClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_simple_update_closure(&self, __f: Ptr<TestSimpleUpdateClosure<CSATestRunner>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_simple_update_closure_csa_test_runner);
        self.m().__policy = __policy::__create::<TestSimpleUpdateClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestSimpleUpdateClosure<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestSimpleUpdateClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_simple_delete_closure(&self, __f: Ptr<TestSimpleDeleteClosure<CSATestRunner>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_simple_delete_closure_csa_test_runner);
        self.m().__policy = __policy::__create::<TestSimpleDeleteClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestSimpleDeleteClosure<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestSimpleDeleteClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_add_at_boundaries_closure(
        &self,
        __f: Ptr<TestAddAtBoundariesClosure<CSATestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_add_at_boundaries_closure_csa_test_runner);
        self.m().__policy = __policy::__create::<TestAddAtBoundariesClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestAddAtBoundariesClosure<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestAddAtBoundariesClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_update_at_boundaries_closure(
        &self,
        __f: Ptr<TestUpdateAtBoundariesClosure<CSATestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_update_at_boundaries_closure_csa_test_runner);
        self.m().__policy = __policy::__create::<TestUpdateAtBoundariesClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestUpdateAtBoundariesClosure<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestUpdateAtBoundariesClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_delete_at_boundaries_closure(
        &self,
        __f: Ptr<TestDeleteAtBoundariesClosure<CSATestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_delete_at_boundaries_closure_csa_test_runner);
        self.m().__policy = __policy::__create::<TestDeleteAtBoundariesClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<TestDeleteAtBoundariesClosure<CSATestRunner>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<TestDeleteAtBoundariesClosure<CSATestRunner>>())
                    .cast::<TestDeleteAtBoundariesClosure<CSATestRunner>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_overwrite_present_at_boundaries_closure(
        &self,
        __f: Ptr<TestOverwritePresentAtBoundariesClosure<CSATestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_overwrite_present_at_boundaries_closure_csa_test_runner);
        self.m().__policy = __policy::__create::<TestOverwritePresentAtBoundariesClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestOverwritePresentAtBoundariesClosure<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() =
                rt::operator_new(size_of::<TestOverwritePresentAtBoundariesClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure(
        &self,
        __f: Ptr<SharedSwissTableTestsTestEmptyClosure<CSATestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_empty_closure_csa_test_runner);
        self.m().__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<SharedSwissTableTestsTestEmptyClosure<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_2(
        &self,
        __f: Ptr<SharedSwissTableTestsTestEmptyClosure_2<CSATestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_empty_closure_csa_test_runner_2);
        self.m().__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure_2<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<SharedSwissTableTestsTestEmptyClosure_2<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure_2<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_3(
        &self,
        __f: Ptr<SharedSwissTableTestsTestEmptyClosure_3<CSATestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_empty_closure_csa_test_runner_3);
        self.m().__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure_3<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<SharedSwissTableTestsTestEmptyClosure_3<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure_3<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_4(
        &self,
        __f: Ptr<SharedSwissTableTestsTestEmptyClosure_4<CSATestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_empty_closure_csa_test_runner_4);
        self.m().__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure_4<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<SharedSwissTableTestsTestEmptyClosure_4<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure_4<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_5(
        &self,
        __f: Ptr<SharedSwissTableTestsTestEmptyClosure_5<CSATestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_empty_closure_csa_test_runner_5);
        self.m().__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure_5<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<SharedSwissTableTestsTestEmptyClosure_5<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure_5<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_resize1_closure(&self, __f: Ptr<TestResize1Closure<CSATestRunner>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_resize1_closure_csa_test_runner);
        self.m().__policy = __policy::__create::<TestResize1Closure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestResize1Closure<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestResize1Closure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_resize2_closure(&self, __f: Ptr<TestResize2Closure<CSATestRunner>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_resize2_closure_csa_test_runner);
        self.m().__policy = __policy::__create::<TestResize2Closure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestResize2Closure<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestResize2Closure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_at_full_capacity_closure(
        &self,
        __f: Ptr<TestAtFullCapacityClosure<CSATestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_at_full_capacity_closure_csa_test_runner);
        self.m().__policy = __policy::__create::<TestAtFullCapacityClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestAtFullCapacityClosure<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestAtFullCapacityClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_same_h2_closure(&self, __f: Ptr<TestSameH2Closure<CSATestRunner>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_same_h2_closure_csa_test_runner);
        self.m().__policy = __policy::__create::<TestSameH2Closure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<TestSameH2Closure<CSATestRunner>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<TestSameH2Closure<CSATestRunner>>())
                    .cast::<TestSameH2Closure<CSATestRunner>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_re_add_same_key_closure(&self, __f: Ptr<TestReAddSameKeyClosure<CSATestRunner>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_re_add_same_key_closure_csa_test_runner);
        self.m().__policy = __policy::__create::<TestReAddSameKeyClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestReAddSameKeyClosure<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestReAddSameKeyClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_beyond_initial_group_closure(
        &self,
        __f: Ptr<TestBeyondInitialGroupClosure<CSATestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_beyond_initial_group_closure_csa_test_runner);
        self.m().__policy = __policy::__create::<TestBeyondInitialGroupClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestBeyondInitialGroupClosure<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestBeyondInitialGroupClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_rehash_inplace_closure(&self, __f: Ptr<TestRehashInplaceClosure<CSATestRunner>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_rehash_inplace_closure_csa_test_runner);
        self.m().__policy = __policy::__create::<TestRehashInplaceClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestRehashInplaceClosure<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestRehashInplaceClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_shrink_closure(&self, __f: Ptr<TestShrinkClosure<CSATestRunner>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_shrink_closure_csa_test_runner);
        self.m().__policy = __policy::__create::<TestShrinkClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestShrinkClosure<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestShrinkClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_shrink_to_initial_closure(
        &self,
        __f: Ptr<TestShrinkToInitialClosure<CSATestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_shrink_to_initial_closure_csa_test_runner);
        self.m().__policy = __policy::__create::<TestShrinkToInitialClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestShrinkToInitialClosure<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestShrinkToInitialClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_shrink_on_delete_closure(
        &self,
        __f: Ptr<TestShrinkOnDeleteClosure<CSATestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_shrink_on_delete_closure_csa_test_runner);
        self.m().__policy = __policy::__create::<TestShrinkOnDeleteClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestShrinkOnDeleteClosure<CSATestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestShrinkOnDeleteClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn new_copy_167(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_296(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> {
    pub unsafe fn __call_func_plain_test_allocation_closure_runtime_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<TestAllocationClosure<RuntimeTestRunner>, Ptr<TestSequence<RuntimeTestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_simple_add_closure_runtime_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<TestSimpleAddClosure<RuntimeTestRunner>, Ptr<TestSequence<RuntimeTestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_simple_update_closure_runtime_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<TestSimpleUpdateClosure<RuntimeTestRunner>, Ptr<TestSequence<RuntimeTestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_simple_delete_closure_runtime_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<TestSimpleDeleteClosure<RuntimeTestRunner>, Ptr<TestSequence<RuntimeTestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_add_at_boundaries_closure_runtime_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<
            TestAddAtBoundariesClosure<RuntimeTestRunner>,
            Ptr<TestSequence<RuntimeTestRunner>>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_update_at_boundaries_closure_runtime_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<
            TestUpdateAtBoundariesClosure<RuntimeTestRunner>,
            Ptr<TestSequence<RuntimeTestRunner>>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_delete_at_boundaries_closure_runtime_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<
            TestDeleteAtBoundariesClosure<RuntimeTestRunner>,
            Ptr<TestSequence<RuntimeTestRunner>>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_overwrite_present_at_boundaries_closure_runtime_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<
            TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>,
            Ptr<TestSequence<RuntimeTestRunner>>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_empty_closure_runtime_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<
            SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>,
            Ptr<TestSequence<RuntimeTestRunner>>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_empty_closure_runtime_test_runner_2(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<
            SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>,
            Ptr<TestSequence<RuntimeTestRunner>>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_empty_closure_runtime_test_runner_3(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<
            SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>,
            Ptr<TestSequence<RuntimeTestRunner>>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_empty_closure_runtime_test_runner_4(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<
            SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>,
            Ptr<TestSequence<RuntimeTestRunner>>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_empty_closure_runtime_test_runner_5(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<
            SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>,
            Ptr<TestSequence<RuntimeTestRunner>>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_resize1_closure_runtime_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<TestResize1Closure<RuntimeTestRunner>, Ptr<TestSequence<RuntimeTestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_resize2_closure_runtime_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<TestResize2Closure<RuntimeTestRunner>, Ptr<TestSequence<RuntimeTestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_at_full_capacity_closure_runtime_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<
            TestAtFullCapacityClosure<RuntimeTestRunner>,
            Ptr<TestSequence<RuntimeTestRunner>>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_same_h2_closure_runtime_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<TestSameH2Closure<RuntimeTestRunner>, Ptr<TestSequence<RuntimeTestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_re_add_same_key_closure_runtime_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<TestReAddSameKeyClosure<RuntimeTestRunner>, Ptr<TestSequence<RuntimeTestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_beyond_initial_group_closure_runtime_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<
            TestBeyondInitialGroupClosure<RuntimeTestRunner>,
            Ptr<TestSequence<RuntimeTestRunner>>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_rehash_inplace_closure_runtime_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<TestRehashInplaceClosure<RuntimeTestRunner>, Ptr<TestSequence<RuntimeTestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_shrink_closure_runtime_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<TestShrinkClosure<RuntimeTestRunner>, Ptr<TestSequence<RuntimeTestRunner>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_shrink_to_initial_closure_runtime_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<
            TestShrinkToInitialClosure<RuntimeTestRunner>,
            Ptr<TestSequence<RuntimeTestRunner>>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_shrink_on_delete_closure_runtime_test_runner(
        p0: *const __policy_storage,
        p1: *mut TestSequence<RuntimeTestRunner>,
    ) {
        Self::__call_func_with_arg::<
            TestShrinkOnDeleteClosure<RuntimeTestRunner>,
            Ptr<TestSequence<RuntimeTestRunner>>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn construct_from_test_allocation_closure_2(&self, __f: Ptr<TestAllocationClosure<RuntimeTestRunner>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_allocation_closure_runtime_test_runner);
        self.m().__policy = __policy::__create::<TestAllocationClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestAllocationClosure<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestAllocationClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_simple_add_closure_2(&self, __f: Ptr<TestSimpleAddClosure<RuntimeTestRunner>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_simple_add_closure_runtime_test_runner);
        self.m().__policy = __policy::__create::<TestSimpleAddClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestSimpleAddClosure<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestSimpleAddClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_simple_update_closure_2(
        &self,
        __f: Ptr<TestSimpleUpdateClosure<RuntimeTestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_simple_update_closure_runtime_test_runner);
        self.m().__policy = __policy::__create::<TestSimpleUpdateClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestSimpleUpdateClosure<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestSimpleUpdateClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_simple_delete_closure_2(
        &self,
        __f: Ptr<TestSimpleDeleteClosure<RuntimeTestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_simple_delete_closure_runtime_test_runner);
        self.m().__policy = __policy::__create::<TestSimpleDeleteClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestSimpleDeleteClosure<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestSimpleDeleteClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_add_at_boundaries_closure_2(
        &self,
        __f: Ptr<TestAddAtBoundariesClosure<RuntimeTestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_add_at_boundaries_closure_runtime_test_runner);
        self.m().__policy = __policy::__create::<TestAddAtBoundariesClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestAddAtBoundariesClosure<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestAddAtBoundariesClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_update_at_boundaries_closure_2(
        &self,
        __f: Ptr<TestUpdateAtBoundariesClosure<RuntimeTestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_update_at_boundaries_closure_runtime_test_runner);
        self.m().__policy = __policy::__create::<TestUpdateAtBoundariesClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestUpdateAtBoundariesClosure<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestUpdateAtBoundariesClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_delete_at_boundaries_closure_2(
        &self,
        __f: Ptr<TestDeleteAtBoundariesClosure<RuntimeTestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_delete_at_boundaries_closure_runtime_test_runner);
        self.m().__policy = __policy::__create::<TestDeleteAtBoundariesClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<TestDeleteAtBoundariesClosure<RuntimeTestRunner>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<TestDeleteAtBoundariesClosure<RuntimeTestRunner>>())
                    .cast::<TestDeleteAtBoundariesClosure<RuntimeTestRunner>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_overwrite_present_at_boundaries_closure_2(
        &self,
        __f: Ptr<TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func =
            Some(Self::__call_func_plain_test_overwrite_present_at_boundaries_closure_runtime_test_runner);
        self.m().__policy = __policy::__create::<TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() =
                rt::operator_new(size_of::<TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_6(
        &self,
        __f: Ptr<SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_empty_closure_runtime_test_runner);
        self.m().__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_7(
        &self,
        __f: Ptr<SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_empty_closure_runtime_test_runner_2);
        self.m().__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_8(
        &self,
        __f: Ptr<SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_empty_closure_runtime_test_runner_3);
        self.m().__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_9(
        &self,
        __f: Ptr<SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_empty_closure_runtime_test_runner_4);
        self.m().__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_10(
        &self,
        __f: Ptr<SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_empty_closure_runtime_test_runner_5);
        self.m().__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_resize1_closure_2(&self, __f: Ptr<TestResize1Closure<RuntimeTestRunner>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_resize1_closure_runtime_test_runner);
        self.m().__policy = __policy::__create::<TestResize1Closure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestResize1Closure<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestResize1Closure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_resize2_closure_2(&self, __f: Ptr<TestResize2Closure<RuntimeTestRunner>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_resize2_closure_runtime_test_runner);
        self.m().__policy = __policy::__create::<TestResize2Closure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestResize2Closure<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestResize2Closure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_at_full_capacity_closure_2(
        &self,
        __f: Ptr<TestAtFullCapacityClosure<RuntimeTestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_at_full_capacity_closure_runtime_test_runner);
        self.m().__policy = __policy::__create::<TestAtFullCapacityClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestAtFullCapacityClosure<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestAtFullCapacityClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_same_h2_closure_2(&self, __f: Ptr<TestSameH2Closure<RuntimeTestRunner>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_same_h2_closure_runtime_test_runner);
        self.m().__policy = __policy::__create::<TestSameH2Closure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<TestSameH2Closure<RuntimeTestRunner>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<TestSameH2Closure<RuntimeTestRunner>>())
                    .cast::<TestSameH2Closure<RuntimeTestRunner>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_re_add_same_key_closure_2(
        &self,
        __f: Ptr<TestReAddSameKeyClosure<RuntimeTestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_re_add_same_key_closure_runtime_test_runner);
        self.m().__policy = __policy::__create::<TestReAddSameKeyClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestReAddSameKeyClosure<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestReAddSameKeyClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_beyond_initial_group_closure_2(
        &self,
        __f: Ptr<TestBeyondInitialGroupClosure<RuntimeTestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_beyond_initial_group_closure_runtime_test_runner);
        self.m().__policy = __policy::__create::<TestBeyondInitialGroupClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestBeyondInitialGroupClosure<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestBeyondInitialGroupClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_rehash_inplace_closure_2(
        &self,
        __f: Ptr<TestRehashInplaceClosure<RuntimeTestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_rehash_inplace_closure_runtime_test_runner);
        self.m().__policy = __policy::__create::<TestRehashInplaceClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestRehashInplaceClosure<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestRehashInplaceClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_shrink_closure_2(&self, __f: Ptr<TestShrinkClosure<RuntimeTestRunner>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_shrink_closure_runtime_test_runner);
        self.m().__policy = __policy::__create::<TestShrinkClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestShrinkClosure<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestShrinkClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_shrink_to_initial_closure_2(
        &self,
        __f: Ptr<TestShrinkToInitialClosure<RuntimeTestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_shrink_to_initial_closure_runtime_test_runner);
        self.m().__policy = __policy::__create::<TestShrinkToInitialClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestShrinkToInitialClosure<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestShrinkToInitialClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_shrink_on_delete_closure_2(
        &self,
        __f: Ptr<TestShrinkOnDeleteClosure<RuntimeTestRunner>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_shrink_on_delete_closure_runtime_test_runner);
        self.m().__policy = __policy::__create::<TestShrinkOnDeleteClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestShrinkOnDeleteClosure<RuntimeTestRunner>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestShrinkOnDeleteClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn new_copy_168(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_297(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)> {
    pub unsafe fn __call_func_plain_test_body_closure_json_value(p0: *const __policy_storage, p1: *mut JsonValue) {
        Self::__call_func_with_arg::<LanguageServerMessageGotoDefinitionTestTestBodyClosure, Ptr<JsonValue>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_json_value_2(p0: *const __policy_storage, p1: *mut JsonValue) {
        Self::__call_func_with_arg::<LanguageServerMessageGotoDefinitionTestTestBodyClosure_2, Ptr<JsonValue>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_json_value_3(p0: *const __policy_storage, p1: *mut JsonValue) {
        Self::__call_func_with_arg::<
            LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure,
            Ptr<JsonValue>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_body_closure_json_value_4(p0: *const __policy_storage, p1: *mut JsonValue) {
        Self::__call_func_with_arg::<LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure, Ptr<JsonValue>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_json_value_5(p0: *const __policy_storage, p1: *mut JsonValue) {
        Self::__call_func_with_arg::<
            LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure,
            Ptr<JsonValue>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_body_closure_json_value_6(p0: *const __policy_storage, p1: *mut JsonValue) {
        Self::__call_func_with_arg::<
            LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure,
            Ptr<JsonValue>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_body_closure_json_value_7(p0: *const __policy_storage, p1: *mut JsonValue) {
        Self::__call_func_with_arg::<LanguageServerMessageInitializeRequestTestTestBodyClosure, Ptr<JsonValue>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_json_value_8(p0: *const __policy_storage, p1: *mut JsonValue) {
        Self::__call_func_with_arg::<
            LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure,
            Ptr<JsonValue>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_body_closure_json_value_9(p0: *const __policy_storage, p1: *mut JsonValue) {
        Self::__call_func_with_arg::<LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure, Ptr<JsonValue>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_59(
        &self,
        __f: Ptr<LanguageServerMessageGotoDefinitionTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_json_value);
        self.m().__policy = __policy::__create::<LanguageServerMessageGotoDefinitionTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<LanguageServerMessageGotoDefinitionTestTestBodyClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<LanguageServerMessageGotoDefinitionTestTestBodyClosure>())
                    .cast::<LanguageServerMessageGotoDefinitionTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_60(
        &self,
        __f: Ptr<LanguageServerMessageGotoDefinitionTestTestBodyClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_json_value_2);
        self.m().__policy = __policy::__create::<LanguageServerMessageGotoDefinitionTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<LanguageServerMessageGotoDefinitionTestTestBodyClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<LanguageServerMessageGotoDefinitionTestTestBodyClosure_2>())
                    .cast::<LanguageServerMessageGotoDefinitionTestTestBodyClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_61(
        &self,
        __f: Ptr<LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_json_value_3);
        self.m().__policy =
            __policy::__create::<LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure>())
                    .cast::<LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_62(
        &self,
        __f: Ptr<LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_json_value_4);
        self.m().__policy = __policy::__create::<LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure>())
                    .cast::<LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_63(
        &self,
        __f: Ptr<LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_json_value_5);
        self.m().__policy =
            __policy::__create::<LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure>();
        } else {
            *self.__buf.__large().m() =
                rt::operator_new(size_of::<LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_64(
        &self,
        __f: Ptr<LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_json_value_6);
        self.m().__policy = __policy::__create::<LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure>())
                    .cast::<LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_65(
        &self,
        __f: Ptr<LanguageServerMessageInitializeRequestTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_json_value_7);
        self.m().__policy = __policy::__create::<LanguageServerMessageInitializeRequestTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<LanguageServerMessageInitializeRequestTestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<LanguageServerMessageInitializeRequestTestTestBodyClosure>())
                    .cast::<LanguageServerMessageInitializeRequestTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_66(
        &self,
        __f: Ptr<LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_json_value_8);
        self.m().__policy = __policy::__create::<
            LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(rt::operator_new(size_of::<LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure>()).cast::<LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure>(), *__f).cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_67(
        &self,
        __f: Ptr<LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_json_value_9);
        self.m().__policy = __policy::__create::<LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure>())
                    .cast::<LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure>(),
                *__f,
            )
            .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut NewIsolateScope)> {
    pub unsafe fn __call_func_plain_test_body_closure_new_isolate_scope(
        p0: *const __policy_storage,
        p1: *mut NewIsolateScope,
    ) {
        Self::__call_func_with_arg_2::<
            WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure,
            Ptr<NewIsolateScope>,
            _,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_body_closure_new_isolate_scope_2(
        p0: *const __policy_storage,
        p1: *mut NewIsolateScope,
    ) {
        Self::__call_func_with_arg_2::<
            WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2,
            Ptr<NewIsolateScope>,
            _,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_body_closure_new_isolate_scope_3(
        p0: *const __policy_storage,
        p1: *mut NewIsolateScope,
    ) {
        Self::__call_func_with_arg_2::<
            WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure,
            Ptr<NewIsolateScope>,
            _,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_test_body_closure_new_isolate_scope_4(
        p0: *const __policy_storage,
        p1: *mut NewIsolateScope,
    ) {
        Self::__call_func_with_arg_2::<
            WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2,
            Ptr<NewIsolateScope>,
            _,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_68(
        &self,
        __f: Ptr<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_new_isolate_scope);
        self.m().__policy = __policy::__create::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>(),
                WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>())
                    .cast::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>(),
                WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_69(
        &self,
        __f: Ptr<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_new_isolate_scope_2);
        self.m().__policy = __policy::__create::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>(),
                WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>())
                    .cast::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>(),
                WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_70(
        &self,
        __f: Ptr<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_new_isolate_scope_3);
        self.m().__policy = __policy::__create::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>(),
                WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>())
                    .cast::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>(),
                WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_71(
        &self,
        __f: Ptr<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_new_isolate_scope_4);
        self.m().__policy = __policy::__create::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>(),
                WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>())
                    .cast::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>(),
                WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_171(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_300(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, usize) -> *mut rt::c_void> {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_fn(__buf: Ptr<__policy_storage>, __args: usize) -> Ptr<rt::c_void> {
        let func = __buf.__small.p().cast::<TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure>();
        type_traits::__invoke_r(func, __args)
    }

    pub unsafe fn __call_func_plain_test_body_closure_usize_3(
        p0: *const __policy_storage,
        p1: usize,
    ) -> *mut rt::c_void {
        Self::__call_func_test_body_closure_fn(Ptr::new(p0), p1).raw()
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_72(
        &self,
        __f: Ptr<TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_body_closure_usize_3);
        self.m().__policy =
            __policy::__create::<TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure>();
        } else {
            *self.__buf.__large().m() =
                rt::operator_new(size_of::<TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure>());
        }
    }
}

impl __policy_func_5 {
    #[inline]
    pub unsafe fn new_copy_7(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_17(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> *const i8> {
    #[inline]
    pub unsafe fn new_copy_9(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_24(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_fn(&self) -> Ptr<i8> { Ptr::new(rt::known(self.__func)(self.__buf.p().raw())) }
}

impl __policy_func<unsafe fn(*const __policy_storage, f64, f64) -> f64> {
    #[inline]
    pub unsafe fn new_copy_11(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, f32) -> f64> {
    #[inline]
    pub unsafe fn new_copy_12(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_29(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_7 {
    #[inline]
    pub unsafe fn new_copy_13(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_30(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_i32_isize(&self, __args: i32, __args_2: isize, __args_3: f32, __args_4: f64) -> f64 {
        rt::known(self.__func)(self.__buf.p().raw(), __args, __args_2, __args_3, __args_4)
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, isize) -> f64> {
    #[inline]
    pub unsafe fn new_copy_14(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_31(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, i32) -> i32> {
    #[inline]
    pub unsafe fn new_copy_17(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, f64) -> isize> {
    #[inline]
    pub unsafe fn new_copy_19(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_39(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> optional_2<EmbedderStackState>> {
    #[inline]
    pub unsafe fn new_copy_20(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_43(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> optional_2<i32>> {
    #[inline]
    pub unsafe fn new_copy_21(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_44(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Type) -> Type> {
    #[inline]
    pub unsafe fn new_copy_133(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_211(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Type, *mut Type) -> Type> {
    #[inline]
    pub unsafe fn new_copy_134(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_212(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, i32)> {
    #[inline]
    pub unsafe fn new_copy_141(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_230(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_embedder_stack_state(&self, __args: EmbedderStackState) {
        rt::known(self.__func)(self.__buf.p().raw(), __args as i32);
    }
}

impl __policy_func_102 {
    #[inline]
    pub unsafe fn new_copy_145(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_238(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_104 {
    #[inline]
    pub unsafe fn new_copy_147(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_240(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_task(
        &self,
        __args: Ptr<unique_ptr<Task, default_delete<Task>>>,
        __args_2: f64,
        __args_3: Ptr<SourceLocation>,
    ) {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2, __args_3.raw());
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut Node, u32)> {
    #[inline]
    pub unsafe fn new_copy_163(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_291(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_node_node(&self, __args: Ptr<Node>, __args_2: Ptr<Node>, __args_3: u32) {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2.raw(), __args_3);
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut string_view) -> bool> {
    #[inline]
    pub unsafe fn destroy_15(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const i32, bool)> {
    #[inline]
    pub unsafe fn destroy_221(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const ParseInfo, *mut DeclarationScope)> {
    #[inline]
    pub unsafe fn destroy_224(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_parse_info(&self, __args: Ptr<ParseInfo>, __args_2: Ptr<DeclarationScope>) {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2.raw());
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Tagged<FixedArray>)> {
    #[inline]
    pub unsafe fn destroy_282(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl function<*mut vector<i32, allocator<i32>>> {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn new_fn() -> Self { Self { __f: __policy_func_15::new_80() } }

    #[inline]
    pub unsafe fn new_copy_fn(other: Ptr<Self>) -> Self { Self { __f: __policy_func_15::new_copy_92(other.__f.p()) } }

    #[inline]
    pub unsafe fn new_move_fn(other: Ptr<Self>) -> Self { Self { __f: __policy_func_15::new_move_76(other.__f.p()) } }

    #[inline]
    pub unsafe fn assign_ptrrtcvoid_fn(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        self.__f.assign_72(Ptr::null());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy_fn(&self) { self.__f.destroy_119(); }
}

impl function<*mut vector<u32, allocator<u32>>> {
    #[inline]
    pub unsafe fn new_fn() -> Self { Self { __f: __policy_func_39::new_83() } }

    #[inline]
    pub unsafe fn new_fn_2() -> Self { Self { __f: __policy_func_39::new_86() } }

    #[inline]
    pub unsafe fn new_copy_fn(other: Ptr<Self>) -> Self { Self { __f: __policy_func_39::new_copy_95(other.__f.p()) } }

    #[inline]
    pub unsafe fn new_copy_fn_2(other: Ptr<Self>) -> Self { Self { __f: __policy_func_39::new_copy_98(other.__f.p()) } }

    #[inline]
    pub unsafe fn new_move_fn(other: Ptr<Self>) -> Self { Self { __f: __policy_func_39::new_move_79(other.__f.p()) } }

    #[inline]
    pub unsafe fn new_move_fn_2(other: Ptr<Self>) -> Self { Self { __f: __policy_func_39::new_move_82(other.__f.p()) } }

    #[inline]
    pub unsafe fn assign_ptrrtcvoid_fn(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        self.__f.assign_75(Ptr::null());
        self.p()
    }

    #[inline]
    pub unsafe fn assign_ptrrtcvoid_fn_2(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        self.__f.assign_78(Ptr::null());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy_fn(&self) { self.__f.destroy_122(); }

    #[inline]
    pub unsafe fn destroy_fn_2(&self) { self.__f.destroy_125(); }
}

impl function_6 {
    #[inline]
    pub unsafe fn from_ptrrtcvoid(p1: Ptr<rt::c_void>) -> Self {
        Self { __f: __policy_func::<unsafe fn(*const __policy_storage)>::new_117() }
    }

    #[inline]
    pub unsafe fn assign_move(&self, __f: Ptr<Self>) -> Ptr<Self> {
        self.__f.assign_move_fn_3(__f.__f.p());
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move_test_body_closure(&self, __f: Ptr<GTestTestAdaptorTestBodyClosure>) -> Ptr<Self> {
        {
            rt::object!(Self, t = Self::construct::<GTestTestAdaptorTestBodyClosure>(*__f));
            t.swap(self.p());
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move_action_adaptor(&self, __f: Ptr<ActionAdaptor<Self>>) -> Ptr<Self> {
        {
            rt::object!(Self, t = Self::construct_2::<ActionAdaptor<Self>>(ActionAdaptor::new_move(__f)));
            t.swap(self.p());
        }
        self.p()
    }
}

impl function_28 {
    #[inline]
    pub unsafe fn from_ptrrtcvoid(p1: Ptr<rt::c_void>) -> Self { Self { __f: __policy_func_101::new_122() } }
}

impl function_4<*const i8, i32, *mut rt::c_void> {
    #[inline]
    pub unsafe fn from_ptrrtcvoid(p1: Ptr<rt::c_void>) -> Self {
        Self { __f: __policy_func::<unsafe fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void>::new_139() }
    }
}

impl function_11<i32> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { __f: __policy_func_7::new_copy_13(other.__f.p()) } }

    /// function invocation:
    #[inline]
    pub unsafe fn call(&self, __args: i32, __args_2: isize, __args_3: f32, __args_4: f64) -> f64 {
        self.__f.call_i32_isize(__args, __args_2, __args_3, __args_4)
    }
}

impl function_3<*const i8> {
    #[inline]
    pub unsafe fn call_fn(&self) -> Ptr<i8> { self.__f.call_fn() }
}

impl function_5<*const __policy_storage, *const ParseInfo, *mut DeclarationScope> {
    #[inline]
    pub unsafe fn call_fn(&self, __args: Ptr<ParseInfo>, __args_2: Ptr<DeclarationScope>) {
        self.__f.call_parse_info(__args, __args_2);
    }
}

impl function<*const __policy_storage, *mut shared_ptr<NativeModule>> {
    #[inline]
    pub unsafe fn call_native_module(&self, mut __args: shared_ptr<NativeModule>) {
        let _args = rt::guard(__args.p());
        self.__f.call(__args.p());
    }
}

impl function_31 {
    #[inline]
    pub unsafe fn call_task(
        &self,
        mut __args: unique_ptr<Task, default_delete<Task>>,
        __args_2: f64,
        __args_3: Ptr<SourceLocation>,
    ) {
        let _args = rt::guard(__args.p());
        self.__f.call_task(__args.p(), __args_2, __args_3);
    }
}

impl function_7<*mut Node, *mut Node, u32> {
    #[inline]
    pub unsafe fn call_node(&self, __args: Ptr<Node>, __args_2: Ptr<Node>, __args_3: u32) {
        self.__f.call_node_node(__args, __args_2, __args_3);
    }
}

impl rt::Destroy for function<*const __policy_storage, *const Graph> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *const Graph>) {
        function::<*const __policy_storage, *const Graph>::destroy(&*this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut shared_ptr<NativeModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut shared_ptr<NativeModule>>) {
        function::<*const __policy_storage, *mut shared_ptr<NativeModule>>::destroy(&*this)
    }
}

impl rt::Destroy for function<*const __policy_storage, usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, usize>) {
        function::<*const __policy_storage, usize>::destroy(&*this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut Tagged<FixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut Tagged<FixedArray>>) {
        function::<*const __policy_storage, *mut Tagged<FixedArray>>::destroy(&*this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut TestSequence<CSATestRunner>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut TestSequence<CSATestRunner>>) {
        function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::destroy(&*this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>) {
        function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::destroy(&*this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut NewIsolateScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut NewIsolateScope>) {
        function::<*const __policy_storage, *mut NewIsolateScope>::destroy(&*this)
    }
}

#[inline]
pub unsafe fn eq_node(__f: Ptr<function_9<*mut Node, *mut Node, *mut Node, *mut Node>>, p2: Ptr<rt::c_void>) -> bool {
    !__f.to_bool()
}

#[inline]
pub unsafe fn eq_fn(__f: Ptr<function_6>, p2: Ptr<rt::c_void>) -> bool { !__f.to_bool() }

impl __hash_impl_2<InlineCacheState> {
    #[inline]
    pub unsafe fn call_inline_cache_state(self, __v: InlineCacheState) -> usize {
        __hash_impl::<i32> { _empty: 0, _of: PhantomData }.call(__v as i32)
    }
}

impl __hash_impl_2<ScriptType> {
    #[inline]
    pub unsafe fn call_script_type(self, __v: ScriptType) -> usize {
        __hash_impl::<i32> { _empty: 0, _of: PhantomData }.call(__v as i32)
    }
}

impl __hash_impl<i32> {
    #[inline]
    pub unsafe fn assign(&self, other: Self) -> Ptr<Self> { self.p() }
}

impl hash<i32> {
    #[inline]
    pub unsafe fn assign(&self, other: Self) -> Ptr<Self> {
        __hash_impl::<i32>::assign(self, __hash_impl::<i32> { _empty: 0, _of: PhantomData });
        self.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNodeType {
    pub _empty: u8,
}

rt::derives!(hash<InlineCacheState> as __hash_impl_2<InlineCacheState>);

rt::derives!(HashNodeType as __hash_impl_2<u32>);

#[inline]
pub unsafe fn invoke_for_each_input_closure(
    ret: Ptr<Status>,
    __f: Ptr<ForEachInputClosure>,
    __args: string_view,
    __args_2: optional_2<i32>,
    __args_3: Ptr<string>,
) {
    __invoke_for_each_input_closure(ret, __f, __args, __args_2, __args_3);
}

#[inline]
pub unsafe fn invoke_member(
    __f: Ptr<rt::MemberFn>,
    __args: Ptr<FuzzTestFuzzerImpl>,
    __args_2: string_view,
    __args_3: optional_2<i32>,
    __args_4: Ptr<FuzzTestFuzzerImplInput>,
) {
    __invoke_member_ref(__f, __args, __args_2, __args_3, __args_4);
}

impl plus<f64> {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> f64 { __x + __y }
}

impl plus<u32> {
    #[inline]
    pub unsafe fn call(self, __x: u32, __y: u32) -> u32 { __x.wrapping_add(__y) }
}

impl plus<u16> {
    #[inline]
    pub unsafe fn call(self, __x: u16, __y: u16) -> u16 { __x.wrapping_add(__y) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct minus {
    pub _empty: u8,
}

impl minus {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> f64 { __x - __y }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multiplies {
    pub _empty: u8,
}

impl multiplies {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> f64 { __x * __y }
}

impl equal_to<f64> {
    #[inline]
    pub unsafe fn call_f64(self, __x: f64, __y: f64) -> bool { __x == __y }
}

impl equal_to<f32> {
    #[inline]
    pub unsafe fn call_f32(self, __x: f32, __y: f32) -> bool { __x == __y }
}

impl equal_to<i64> {
    #[inline]
    pub unsafe fn call_i64(self, __x: i64, __y: i64) -> bool { __x == __y }
}

impl equal_to<i16> {
    #[inline]
    pub unsafe fn call_i16(self, __x: i16, __y: i16) -> bool { __x == __y }
}

impl equal_to<i8> {
    #[inline]
    pub unsafe fn call_i8(self, __x: i8, __y: i8) -> bool { __x == __y }
}

impl equal_to<u64> {
    #[inline]
    pub unsafe fn call_u64(self, __x: u64, __y: u64) -> bool { __x == __y }
}

impl equal_to<SnapshotScopeId> {
    #[inline]
    pub unsafe fn call_snapshot_scope_id(self, __x: SnapshotScopeId, __y: SnapshotScopeId) -> bool { __x.eq(__y) }
}

impl equal_to<InlineCacheState> {
    #[inline]
    pub unsafe fn call_inline_cache_state(self, __x: InlineCacheState, __y: InlineCacheState) -> bool { __x == __y }
}

impl equal_to<ScriptType> {
    #[inline]
    pub unsafe fn call_script_type(self, __x: ScriptType, __y: ScriptType) -> bool { __x == __y }
}

impl equal_to<CanonicalTypeIndex> {
    #[inline]
    pub unsafe fn call_canonical_type_index(self, __x: CanonicalTypeIndex, __y: CanonicalTypeIndex) -> bool {
        __x.eq(__y)
    }
}

impl EqualToVoid {
    #[inline]
    pub unsafe fn call_embedder_stack_state(self, __t: EmbedderStackState, __u: EmbedderStackState) -> bool {
        __t == __u
    }

    #[inline]
    pub unsafe fn call_f64(self, __t: f64, __u: f64) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_f32(self, __t: f32, __u: f32) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_isize(self, __t: isize, __u: isize) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_use_counter_feature(
        self,
        __t: pair<UseCounterFeature, i32>,
        __u: pair<UseCounterFeature, i32>,
    ) -> bool {
        eq_use_counter_feature(__t, __u)
    }

    #[inline]
    pub unsafe fn call_u8(self, __t: u8, __u: u8) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_u32(self, __t: u32, __u: u32) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_usize_u32(self, __t: usize, __u: u32) -> bool { __t == __u as usize }

    #[inline]
    pub unsafe fn call_usize_usize(self, __t: usize, __u: usize) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_u16(self, __t: u16, __u: u16) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_shared_array_buffer(
        self,
        __t: Ptr<Local<SharedArrayBuffer>>,
        __u: Ptr<Local<SharedArrayBuffer>>,
    ) -> bool {
        (*__t).eq(__u)
    }

    #[inline]
    pub unsafe fn call_heap_object(self, __t: Handle_2<HeapObject>, __u: Handle_2<HeapObject>) -> bool {
        eq(
            Ptr::to(&mut <DirectHandle<HeapObject>>::from_handle(__t)),
            Ptr::to(&mut <DirectHandle<HeapObject>>::from_handle(__u)),
        )
    }

    #[inline]
    pub unsafe fn call_machine_representation(self, __t: MachineRepresentation, __u: MachineRepresentation) -> bool {
        __t == __u
    }

    #[inline]
    pub unsafe fn call_machine_type(self, __t: MachineType, __u: MachineType) -> bool { __t.eq(__u) }

    #[inline]
    pub unsafe fn call_try_abort_result(self, __t: TryAbortResult, __u: TryAbortResult) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_number_operation_hint(self, __t: NumberOperationHint, __u: NumberOperationHint) -> bool {
        __t == __u
    }

    #[inline]
    pub unsafe fn call_node_ptrrtcvoid(self, __t: Ptr<Node>, __u: Ptr<Ptr<rt::c_void>>) -> bool { __t.is_null() }
}

impl less<CrashKeyId> {
    #[inline]
    pub unsafe fn call(self, __x: CrashKeyId, __y: CrashKeyId) -> bool { (__x as i32) < __y as i32 }
}

impl less<MachineRepresentation> {
    #[inline]
    pub unsafe fn call(self, __x: MachineRepresentation, __y: MachineRepresentation) -> bool { (__x as u8) < __y as u8 }
}

impl less<ShuffleKey> {
    #[inline]
    pub unsafe fn call(self, __x: ShuffleKey, __y: ShuffleKey) -> bool { (__x as i32) < __y as i32 }
}

impl LessVoid {
    #[inline]
    pub unsafe fn call_use_counter_feature(self, __t: UseCounterFeature, __u: UseCounterFeature) -> bool {
        (__t as i32) < __u as i32
    }

    #[inline]
    pub unsafe fn call_machine_representation(self, __t: MachineRepresentation, __u: MachineRepresentation) -> bool {
        (__t as u8) < __u as u8
    }

    #[inline]
    pub unsafe fn call_interpreter_state_key(self, __t: InterpreterStateKey, __u: InterpreterStateKey) -> bool {
        __t.lt(__u)
    }

    #[inline]
    pub unsafe fn call_shuffle_key(self, __t: ShuffleKey, __u: ShuffleKey) -> bool { (__t as i32) < __u as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_equal {
    pub _empty: u8,
}

impl less_equal {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> bool { __x <= __y }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct greater_equal {
    pub _empty: u8,
}

impl greater_equal {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> bool { __x >= __y }
}

impl greater<f64> {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> bool { __x > __y }
}

impl __perfect_forward_impl<Ptr<FuzzTestFuzzerImpl>> {
    #[inline]
    pub unsafe fn call_with_2_args(
        &self,
        __args: string_view,
        __args_2: optional_2<i32>,
        __args_3: Ptr<FuzzTestFuzzerImplInput>,
    ) {
        rt::zeroed!(__bind_front_op).call_fuzz_test_fuzzer_impl(
            get_mut_ptr_0_member(self.__bound_args.p()),
            *get_mut_ptr_1_member(self.__bound_args.p()),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __perfect_forward_impl<Ptr<RuntimeWatchdog>> {
    #[inline]
    pub unsafe fn call(&self) {
        rt::zeroed!(__bind_front_op)
            .call_runtime_watchdog(get_member_0(self.__bound_args.p()), *get_member_1(self.__bound_args.p()));
    }
}
