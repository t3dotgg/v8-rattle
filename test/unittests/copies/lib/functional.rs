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

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_callbacks::{CrashKeyId, CrashKeySize, GCCallbackFlags, GCType};
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{CompiledWasmModule, ModuleCachingInterface};
use crate::lib::type_traits;
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::absl::functional::any_invocable::AnyInvocable;
use crate::lib::absl::functional::internal::any_invocable::{CoreImplStringView, Impl_2};
use crate::lib::absl::types::span::Span;
use crate::lib::functional::{
    EqualToVoid, LessVoid, __bind_front_op, __bind_front_t, __hash_impl, __hash_impl_2, __is_null, __is_null_fn,
    __is_null_fn_2, __perfect_forward_impl, __policy, __policy_func, __policy_func_11, __policy_func_110,
    __policy_func_113, __policy_func_114, __policy_func_115, __policy_func_116, __policy_func_118, __policy_func_120,
    __policy_func_122, __policy_func_123, __policy_func_124, __policy_func_126, __policy_func_127, __policy_func_128,
    __policy_func_129, __policy_func_131, __policy_func_134, __policy_func_16, __policy_func_166, __policy_func_167,
    __policy_func_168, __policy_func_17, __policy_func_171, __policy_func_172, __policy_func_173, __policy_func_174,
    __policy_func_175, __policy_func_18, __policy_func_26, __policy_func_27, __policy_func_28, __policy_func_29,
    __policy_func_31, __policy_func_32, __policy_func_33, __policy_func_34, __policy_func_36, __policy_func_37,
    __policy_func_38, __policy_func_39, __policy_func_57, __policy_func_59, __policy_func_60, __policy_func_61,
    __policy_func_62, __policy_func_63, __policy_func_64, __policy_func_75, __policy_func_8, __policy_func_9,
    __policy_storage, __throw_bad_function_call_2, equal_to, function, function_11, function_116, function_117,
    function_119, function_2, function_3, function_41, function_42, function_43, function_44, function_6, function_74,
    function_75, function_78, greater, hash, less, plus,
};
use crate::lib::memory::{UniquePtrTask, shared_ptr};
use crate::lib::optional::optional;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{get_0_tuple_ref, get_1_tuple_ref, get_move, get_move_1_3};
use crate::lib::type_traits::{
    __invoke_3, __invoke_ptr, __invoke_r, __invoke_r_2, __invoke_r_3, __invoke_r_isize_ref, __invoke_r_move_2,
    __invoke_r_ref, __invoke_r_ref_2, __invoke_r_void, __invoke_r_void_3, __invoke_r_void_move_2,
    __invoke_r_void_native_module, __invoke_r_void_ref, __invoke_r_void_ref_2, integral_constant,
};
use crate::lib::typeinfo::type_info;
use crate::lib::utility::pair;
use crate::lib::variant::VariantValue;
use crate::lib::vector::{
    VectorArrayType, VectorDefaultExportKind, VectorDriverActionKind, VectorDriverActionSpecAllocator,
    VectorDriverActionSpecVectorAllocator, VectorEdgeKind, VectorEdgeSpecAllocator, VectorEdgeSpecVectorAllocator,
    VectorF64Allocator, VectorFieldTypeAllocator, VectorFieldTypeVectorAllocator, VectorFlags, VectorFloat32,
    VectorFunctionTypeAllocator, VectorFunctionTypeVariantAllocator, VectorFuzzBinopOpAllocator,
    VectorFuzzBinopOpVectorAllocator, VectorFuzzExtMulPairwiseTree, VectorGenericKind, VectorI32Allocator,
    VectorI32ArrayAllocator, VectorI32SetAllocator, VectorI32SetTupleAllocator, VectorI32TupleAllocator,
    VectorI32TupleAllocatorI32Tuple, VectorI32TupleAllocatorU8, VectorI32VectorAllocator,
    VectorI32VectorTupleAllocator, VectorI8Allocator, VectorModuleAllocator, VectorModuleGraphSpecAllocator,
    VectorModuleGraphSpecTupleAllocator, VectorModuleVectorAllocator, VectorModuleVectorTupleAllocator,
    VectorNullability, VectorNumTypeAllocator, VectorNumTypeVariantAllocator, VectorOpKind,
    VectorRecursionGroupAllocator, VectorRecursionGroupVectorAllocator, VectorRefType, VectorSharedFlag,
    VectorSimd128Allocator, VectorSimd128ArrayAllocator2, VectorSimd128ArrayAllocator3, VectorSimd128ArrayAllocator4,
    VectorSimd128ArrayTupleAllocator, VectorSourceModuleSpecAllocator, VectorSourceModuleSpecVectorAllocator,
    VectorStmtSpecAllocator, VectorStmtSpecVectorAllocator, VectorStringMapAllocator, VectorStringPairAllocatorValue,
    VectorStringTupleAllocatorI8Allocator, VectorStringTupleAllocatorString, VectorStringTupleAllocatorU16,
    VectorStringTupleAllocatorU8, VectorStructType, VectorSubTypeAllocator, VectorSubTypeVectorAllocator,
    VectorSyntheticModuleKindAllocator, VectorSyntheticModuleKindVectorAllocator, VectorThenExportSpec,
    VectorThenSettleKind, VectorU16Allocator, VectorU16VectorAllocator, VectorU32Allocator, VectorU8ArrayAllocator16,
    VectorU8VectorAllocator, VectorValTypeAllocator, VectorValTypeVectorAllocator, VectorValueAllocator,
    VectorValueTypeAllocator, VectorValueVectorAllocator, VectorWasmOpcode, VectorWasmOpcodeFloat32,
    VectorWasmOpcodeFuzzBinopOp, VectorWasmOpcodeI32, VectorWasmOpcodeSimd128, VectorWasmOpcodeU8, VectorWasmType,
    VectorWrapperKind,
};
use crate::src::ast::scopes::DeclarationScope;
use crate::src::base::flags::FlagsPropertyHandlerFlags;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::code_stub_assembler::{LogicalAndClosure, LogicalOrClosure};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{BoolT, TNode};
use crate::src::common::globals::InlineCacheState;
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObserverObservation, ObservableNodeState};
use crate::src::compiler::simplified_operator::NumberOperationHint;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducerMachineLoweringReducer;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{V, WordWithBits};
use crate::src::compiler::turboshaft::machine_lowering_reducer::{
    MachineLoweringReducerCreateSubstringClosure, MachineLoweringReducerCreateSubstringClosure_2,
    MachineLoweringReducerReduceDoubleArrayMinMaxClosure, MachineLoweringReducerReduceNewArrayClosure,
    MachineLoweringReducerReduceStringLocaleCompareIntlClosure,
};
use crate::src::copies::lib::vector::VectorBoolAllocator;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::script::ScriptType;
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::torque::ls::json::JsonValue;
use crate::src::wasm::value_type::CanonicalTypeIndex;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::zone::zone::Zone;
use crate::test_::common::code_assembler_tester::{
    CodeAssemblerTesterClosure, CodeAssemblerTesterClosure_6, CodeAssemblerTesterClosure_9,
};
use crate::test_::unittests::api::api_wasm_unittest::{
    ApiWasmTestWasmModuleCompilationBasicTestTestBodyClosure,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure,
    ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure, FinishModuleCompilationClosure,
    WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure,
};
use crate::test_::unittests::api::gc_callbacks_unittest::{
    GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure,
    GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure_2,
    GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure,
    GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure_2,
    GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure,
    GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2,
};
use crate::test_::unittests::api::interceptor_unittest::IndexedIterableToListCallbackClosure;
use crate::test_::unittests::api::isolate_unittest::{
    IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure,
    IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure_2,
};
use crate::test_::unittests::codegen::code_stub_assembler_unittest::{
    CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure,
    CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2,
    CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3,
};
use crate::test_::unittests::compiler::calls_with_arraylike_or_spread_unittest::{
    CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure,
    CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure_2,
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
use crate::test_::unittests::compiler::typer_unittest::{
    TestBinaryMonotonicityClosure, TestUnaryMonotonicityClosure, TyperTestManualOperationNumberMaxTestTestBodyClosure,
    TyperTestManualOperationNumberMinTestTestBodyClosure,
    TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure,
    TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_10,
    TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_11,
    TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_12,
    TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_13,
    TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_14,
    TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_15,
    TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_16,
    TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_2,
    TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_3,
    TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_4,
    TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_5,
    TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_6,
    TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_7,
    TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_8,
    TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_9,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_10,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_11,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_12,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_13,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_14,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_15,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_16,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_17,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_18,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_19,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_2,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_20,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_21,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_22,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_23,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_24,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_25,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_26,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_27,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_28,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_29,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_3,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_30,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_31,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_32,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_33,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_34,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_35,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_4,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_5,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_6,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_7,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_8,
    TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_9,
    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure,
    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_10,
    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_11,
    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_12,
    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_13,
    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_14,
    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_15,
    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_16,
    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_2,
    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_3,
    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_4,
    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_5,
    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_6,
    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_7,
    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_8,
    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_9,
};
use crate::test_::unittests::compiler::verify_type_unittest::{
    VerifyTypeTestTestVerifyTypeTestTestBodyClosure, VerifyTypeTestTestVerifyTypeTestTestBodyClosure_2,
};
use crate::test_::unittests::copies::lib::type_traits::{
    __invoke_fast_type_id_type, __invoke_fuzz_test, __invoke_fuzz_test_fuzzer_impl, __invoke_r_i32, __invoke_r_isize,
    __invoke_string_view_fn, __invoke_string_view_for_each_input_closure, __invoke_string_view_member,
};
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
use crate::test_::unittests::heap::global_handles_unittest::{
    GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure, GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2,
};
use crate::test_::unittests::heap::heap_unittest::TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure;
use crate::test_::unittests::inspector::inspector_unittest::{
    InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure,
    InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2,
    InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3,
    InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4,
};
use crate::test_::unittests::libplatform::default_platform_unittest::DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure;
use crate::test_::unittests::libplatform::default_worker_threads_task_runner_unittest::{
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
    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3, SetTimeAndWakeUpRunnerClosure,
};
use crate::test_::unittests::libsampler::signals_and_mutexes_unittest::{
    SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure, SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2,
    SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_3,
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
use crate::test_::unittests::parser::parsing_unittest::{
    ParsingTestLexicalLoopVariableTestTestBodyClosure, ParsingTestLexicalLoopVariableTestTestBodyClosure_2,
    ParsingTestLexicalLoopVariableTestTestBodyClosure_3, ParsingTestLexicalLoopVariableTestTestBodyClosure_4,
};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryFlagsClosure_2;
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
use crate::test_::unittests::wasm::c_wasm_entry_unittest::{
    CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure,
    CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure,
    CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure,
    CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure,
    CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure,
    CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure,
};
use crate::test_::unittests::wasm::compilation_cache_unittest::TestModuleSharingBetweenIsolatesClosure;
use crate::test_::unittests::wasm::run_wasm_simd_unittest::{
    RunWasmSimdTestRunWasmTurbofanRegressStoreInfoCompareCollisionTestTestBodyClosure,
    RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure, ShuffleKey,
};
use crate::test_::unittests::wasm::run_wasm_unittest::{
    RunWasmI32AddOnDifferentRegistersClosure, RunWasmI32DivSOnDifferentRegistersClosure,
    RunWasmI32DivUOnDifferentRegistersClosure, RunWasmI32MulOnDifferentRegistersClosure,
    RunWasmI32RemSOnDifferentRegistersClosure, RunWasmI32RemUOnDifferentRegistersClosure,
    RunWasmI32ShlOnDifferentRegistersClosure, RunWasmI32ShrSOnDifferentRegistersClosure,
    RunWasmI32ShrUOnDifferentRegistersClosure, RunWasmI32SubOnDifferentRegistersClosure,
    RunWasmI64AddOnDifferentRegistersClosure, RunWasmI64DivSOnDifferentRegistersClosure,
    RunWasmI64DivUOnDifferentRegistersClosure, RunWasmI64MulOnDifferentRegistersClosure,
    RunWasmI64RemSOnDifferentRegistersClosure, RunWasmI64RemUOnDifferentRegistersClosure,
    RunWasmI64ShlOnDifferentRegistersClosure, RunWasmI64ShrSOnDifferentRegistersClosure,
    RunWasmI64ShrUOnDifferentRegistersClosure, RunWasmI64SubOnDifferentRegistersClosure,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::Closure;
use crate::test_::unittests::wasm::streaming_compilation_unittest::{
    FinishStreamWithCachedModuleBytesClosure, RunStreamFinishStreamInApiInterruptIsDeferredClosure,
    RunStreamFinishStreamInApiInterruptIsDeferredClosure_2, RunStreamFinishStreamInApiInterruptIsDeferredClosure_3,
    RunStreamFinishStreamInApiInterruptIsDeferredClosure_4,
    RunStreamRegressCachingTimeoutStuckAfterHardThresholdClosure,
    RunStreamTestDestroyDuringDeserializationFinishClosure, RunStreamTestDestroyDuringDeserializationFinishClosure_2,
    RunStreamTestHardCachingThresholdClosure, RunStreamTestIncrementalCachingClosure,
    RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure,
    RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure,
};
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::{
    BreakPointClosure, RunWasmWasmRemoveAllBreakPointClosure, RunWasmWasmRemoveBreakPointClosure,
    RunWasmWasmRemoveLastBreakPointClosure,
};
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::{
    NewIsolateScope, WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure,
    WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure_2,
    WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure,
    WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure_2,
    WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure,
    WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2,
    WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure,
    WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2,
};
use crate::test_::unittests::wasm::wasm_simd_utils::TSSimd256VerifyScopeClosure;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::fuzzing_bit_gen::FuzzingBitGenInvokeMockClosure;
use crate::third_party::fuzztest::src::fuzztest::fuzztest_macros::ReadFilesFromDirectoryClosure;
use crate::third_party::fuzztest::src::fuzztest::init_fuzztest::ListRegisteredTestsClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::ConfigurationClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFABuildEntireDFAClosure_2;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::fuzztest::src::fuzztest::internal::googletest_adaptor::GTestTestAdaptorTestBodyClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    ForEachInputClosure, FuzzTest, FuzzTestFuzzerImpl, FuzzTestFuzzerImplInput, RuntimeWatchdog,
};
use crate::third_party::fuzztest::src::fuzztest::internal::subprocess::RunCommandClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{DictionaryEntry, eq_u8};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    IgnoreArgs, OnceActionIgnoreIncomingArguments, OnceActionIgnoreIncomingArgumentsReduction,
    OnceActionStdFunctionAdaptor, OnceActionStdFunctionAdaptorUsize, ReturnActionImpl,
    ReturnActionImplSharedArrayBuffer, ReturnActionImplU32, ReturnActionOnceImplU32,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    TypedExpectationActionAdaptor, TypedExpectationActionAdaptor_2,
};

impl __bind_front_op {
    #[inline]
    pub unsafe fn call_fuzz_test_fuzzer_impl(
        self,
        __args: *mut rt::MemberFn,
        __args_2: *mut FuzzTestFuzzerImpl,
        __args_3: basic_string_view<i8, CharTraitsI8>,
        __args_4: optional<i32>,
        __args_5: *mut FuzzTestFuzzerImplInput,
    ) {
        invoke_member_ref(__args, __args_2, __args_3, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn call_runtime_watchdog(self, __args: *mut rt::MemberFn, __args_2: *mut RuntimeWatchdog) {
        invoke_member(__args, __args_2);
    }
}

pub static CREATE_POLICY_TEST_BODY_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_CREATE_SUBSTRING_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_create_substring_closure),
    __destroy: Some(__policy::__large_destroy_c_create_substring_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_7: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_10),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_10),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_14),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_14),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_ACTION_ADAPTOR_8: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_action_adaptor_4),
    __destroy: Some(__policy::__large_destroy_c_action_adaptor_4),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_13: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_16),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_16),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_STRING_LOCALE_COMPARE_INTL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_string_locale_compare_intl_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_string_locale_compare_intl_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_8: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_11),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_11),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BUILD_ENTIRE_DFA_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_build_entire_dfa_closure),
    __destroy: Some(__policy::__large_destroy_c_build_entire_dfa_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TS_SIMD256_VERIFY_SCOPE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_ts_simd256_verify_scope_closure),
    __destroy: Some(__policy::__large_destroy_c_ts_simd256_verify_scope_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_12: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_17),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_17),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_7: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_13),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_13),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_9),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_9),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_15: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_5),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_5),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_12: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_7),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_7),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_2),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_LOGICAL_ANY_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_logical_any_closure),
    __destroy: Some(__policy::__large_destroy_c_logical_any_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_ACTION_ADAPTOR_6: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_action_adaptor_3),
    __destroy: Some(__policy::__large_destroy_c_action_adaptor_3),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_9: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_5),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_5),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_11: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_18),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_18),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_U32_MAYBE_ONCE_IMPL_IGNORE_INCOMING_ARGUMENTS_STD_FUNCTION_ADAPTOR: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_u32_maybe_once_impl_ignore_incoming_arguments_std_function_adaptor),
        __destroy: Some(__policy::__large_destroy_c_u32_maybe_once_impl_ignore_incoming_arguments_std_function_adaptor),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_REDUCE_DOUBLE_ARRAY_MIN_MAX_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_double_array_min_max_closure_2),
    __destroy: Some(__policy::__large_destroy_c_reduce_double_array_min_max_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_3),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_3),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_6: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_9),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_9),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_ACTION_ADAPTOR_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_action_adaptor),
    __destroy: Some(__policy::__large_destroy_c_action_adaptor),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_18: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_6),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_6),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_11: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_12),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_12),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_8: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_12),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_12),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_6: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_14),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_14),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_SHARED_ARRAY_BUFFER: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_shared_array_buffer),
    __destroy: Some(__policy::__large_destroy_c_shared_array_buffer),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_ACTION_ADAPTOR_7: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_action_adaptor_6),
    __destroy: Some(__policy::__large_destroy_c_action_adaptor_6),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_CREATE_SUBSTRING_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_create_substring_closure_4),
    __destroy: Some(__policy::__large_destroy_c_create_substring_closure_3),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCTION: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduction),
    __destroy: Some(__policy::__large_destroy_c_reduction),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_4: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_7),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_7),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_USIZE_ONCE_IMPL_STD_FUNCTION_ADAPTOR: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_usize_once_impl_std_function_adaptor),
    __destroy: Some(__policy::__large_destroy_c_usize_once_impl_std_function_adaptor),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_10: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_6),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_6),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_ACTION_ADAPTOR_4: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_action_adaptor_7),
    __destroy: Some(__policy::__large_destroy_c_action_adaptor_7),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_5: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_8),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_8),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_USIZE_IMPL: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_usize_impl),
    __destroy: Some(__policy::__large_destroy_c_usize_impl),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_INDEXED_ITERABLE_TO_LIST_CALLBACK_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_indexed_iterable_to_list_callback_closure),
    __destroy: Some(__policy::__large_destroy_c_indexed_iterable_to_list_callback_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_10: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_10),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_10),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_U32_MAYBE_IMPL_IGNORE_ARGS: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_u32_maybe_impl_ignore_args),
    __destroy: Some(__policy::__large_destroy_c_u32_maybe_impl_ignore_args),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_14: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_15),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_15),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_ACTION_ADAPTOR: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_action_adaptor_2),
    __destroy: Some(__policy::__large_destroy_c_action_adaptor_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_RUN_WASM_WASM_REMOVE_ALL_BREAK_POINT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_run_wasm_wasm_remove_all_break_point_closure),
    __destroy: Some(__policy::__large_destroy_c_run_wasm_wasm_remove_all_break_point_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_16: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_4),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_4),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_2),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_ACTION_ADAPTOR_5: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_action_adaptor_5),
    __destroy: Some(__policy::__large_destroy_c_action_adaptor_5),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_17: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_3),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_3),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_ACTION_ADAPTOR_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_action_adaptor_8),
    __destroy: Some(__policy::__large_destroy_c_action_adaptor_8),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_NEW_ARRAY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_new_array_closure_2),
    __destroy: Some(__policy::__large_destroy_c_reduce_new_array_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_13: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_8),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_8),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_LOGICAL_ANY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_logical_any_closure_2),
    __destroy: Some(__policy::__large_destroy_c_logical_any_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_5: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_4: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_4),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_4),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_9: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_11),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_11),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_14: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_test_body_closure_std_function_adaptor_13),
    __destroy: Some(__policy::__large_destroy_c_test_body_closure_std_function_adaptor_13),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

impl __policy {
    pub unsafe extern "C" fn __large_clone_c_logical_any_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<LogicalAnyClosureBoolT>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_logical_any_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<LogicalAnyClosureTestBodyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_new_array_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<
            MachineLoweringReducerReduceNewArrayClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_double_array_min_max_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<
            MachineLoweringReducerReduceDoubleArrayMinMaxClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_create_substring_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<
            MachineLoweringReducerCreateSubstringClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_create_substring_closure_4(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<
            MachineLoweringReducerCreateSubstringClosure_2<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_string_locale_compare_intl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<
            MachineLoweringReducerReduceStringLocaleCompareIntlClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_indexed_iterable_to_list_callback_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<IndexedIterableToListCallbackClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_3(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_4(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_5(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_6(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance>(
            p0,
        )
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_7(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<VerifyTypeTestTestVerifyTypeTestTestBodyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_8(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_9(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_10(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_11(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2>(
            p0,
        )
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_12(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3>(
            p0,
        )
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_13(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4>(
            p0,
        )
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_14(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5>(
            p0,
        )
    }

    pub unsafe extern "C" fn __large_clone_c_run_wasm_wasm_remove_all_break_point_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<RunWasmWasmRemoveAllBreakPointClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_15(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_3::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_16(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_3::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_17(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_3::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_18(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_3::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_ts_simd256_verify_scope_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_3::<TSSimd256VerifyScopeClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_build_entire_dfa_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<RegexpDFABuildEntireDFAClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_u32_maybe_impl_ignore_args(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_5::<IgnoreArgs<ReturnActionImplU32>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_shared_array_buffer(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_5::<IgnoreArgs<ReturnActionImplSharedArrayBuffer>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_5::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_5::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_3(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_5::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_4(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_5::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_usize_once_impl_std_function_adaptor(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_5::<OnceActionStdFunctionAdaptorUsize>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_5(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_5::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_6(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_5::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_7(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_5::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_8(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_5::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_u32_maybe_once_impl_ignore_incoming_arguments_std_function_adaptor(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_5::<OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArguments<ReturnActionOnceImplU32>>>(
            p0,
        )
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_9(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_5::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_10(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_5::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_11(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_5::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_12(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_5::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_13(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_5::<OnceActionStdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduction(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_5::<OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsReduction>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_14(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_5::<OnceActionStdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>>(
            p0,
        )
    }

    pub unsafe extern "C" fn __large_clone_c_usize_impl(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_5::<ReturnActionImpl<i32, usize>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_5::<TypedExpectationActionAdaptor<function_3<*mut Isolate>>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_5::<TypedExpectationActionAdaptor<function_2<usize>>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_3(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_5::<TypedExpectationActionAdaptor<function_41>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_4(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_5::<TypedExpectationActionAdaptor<function_42>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_5(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_5::<TypedExpectationActionAdaptor<function_43>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_6(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_5::<TypedExpectationActionAdaptor<function_44>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_7(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_5::<TypedExpectationActionAdaptor_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_8(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_5::<TypedExpectationActionAdaptor<function_6>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_logical_any_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<LogicalAnyClosureTestBodyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_logical_any_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<LogicalAnyClosureBoolT>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_new_array_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            MachineLoweringReducerReduceNewArrayClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_double_array_min_max_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            MachineLoweringReducerReduceDoubleArrayMinMaxClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_create_substring_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            MachineLoweringReducerCreateSubstringClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_create_substring_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            MachineLoweringReducerCreateSubstringClosure_2<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_string_locale_compare_intl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            MachineLoweringReducerReduceStringLocaleCompareIntlClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_indexed_iterable_to_list_callback_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<IndexedIterableToListCallbackClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_4(p0: *mut rt::c_void) {
        Self::__large_destroy::<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_5(p0: *mut rt::c_void) {
        Self::__large_destroy::<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_6(p0: *mut rt::c_void) {
        Self::__large_destroy::<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance>(
            p0,
        )
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_7(p0: *mut rt::c_void) {
        Self::__large_destroy::<VerifyTypeTestTestVerifyTypeTestTestBodyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_8(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_9(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_10(p0: *mut rt::c_void) {
        Self::__large_destroy::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure>(
            p0,
        )
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_11(p0: *mut rt::c_void) {
        Self::__large_destroy::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2>(
            p0,
        )
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_12(p0: *mut rt::c_void) {
        Self::__large_destroy::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3>(
            p0,
        )
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_13(p0: *mut rt::c_void) {
        Self::__large_destroy::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4>(
            p0,
        )
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_14(p0: *mut rt::c_void) {
        Self::__large_destroy::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5>(
            p0,
        )
    }

    pub unsafe extern "C" fn __large_destroy_c_run_wasm_wasm_remove_all_break_point_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<RunWasmWasmRemoveAllBreakPointClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_15(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_16(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_17(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_18(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_ts_simd256_verify_scope_closure(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<TSSimd256VerifyScopeClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_build_entire_dfa_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<RegexpDFABuildEntireDFAClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_u32_maybe_impl_ignore_args(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<IgnoreArgs<ReturnActionImplU32>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_shared_array_buffer(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<IgnoreArgs<ReturnActionImplSharedArrayBuffer>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_2(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_3(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_4(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_usize_once_impl_std_function_adaptor(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<OnceActionStdFunctionAdaptorUsize>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_5(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_6(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_7(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_8(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_u32_maybe_once_impl_ignore_incoming_arguments_std_function_adaptor(
        p0: *mut rt::c_void,
    ) {
        Self::__large_destroy_2::<
            OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArguments<ReturnActionOnceImplU32>>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_9(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_10(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_11(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_12(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_13(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<OnceActionStdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduction(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsReduction>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_14(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            OnceActionStdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_usize_impl(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<ReturnActionImpl<i32, usize>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<TypedExpectationActionAdaptor<function_3<*mut Isolate>>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_2(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<TypedExpectationActionAdaptor<function_2<usize>>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_3(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<TypedExpectationActionAdaptor<function_41>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_4(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<TypedExpectationActionAdaptor<function_42>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_5(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<TypedExpectationActionAdaptor<function_43>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_6(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<TypedExpectationActionAdaptor<function_44>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_7(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<TypedExpectationActionAdaptor_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_8(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<TypedExpectationActionAdaptor<function_6>>(p0)
    }
}

impl __policy_func_17 {
    #[inline]
    pub unsafe fn __empty_func_isolate(p1: *const __policy_storage, p2: *mut Isolate) -> bool {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn __call_func_value_serializer_test_with_host_object_closure(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> bool {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ValueSerializerTestWithHostObjectClosure;
        __invoke_r_3::<
            *mut ValueSerializerTestWithHostObjectClosure,
            *mut Isolate,
            bool,
            ValueSerializerTestWithHostObjectClosure,
            *mut Isolate,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor_isolate(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> bool {
        let func = *(*__buf).__large()
            as *mut OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
            >;
        __invoke_r_3::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
            >,
            *mut Isolate,
            bool,
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
            >,
            *mut Isolate,
            (),
            0,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor_isolate_2(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> bool {
        let func = *(*__buf).__large()
            as *mut OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure,
            >;
        __invoke_r_3::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>,
            *mut Isolate,
            bool,
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>,
            *mut Isolate,
            (),
            0,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor_isolate_3(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> bool {
        let func = *(*__buf).__large()
            as *mut OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure,
            >;
        __invoke_r_3::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>,
            *mut Isolate,
            bool,
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>,
            *mut Isolate,
            (),
            0,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor_isolate_4(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> bool {
        let func = *(*__buf).__large()
            as *mut OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure,
            >;
        __invoke_r_3::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure,
            >,
            *mut Isolate,
            bool,
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure,
            >,
            *mut Isolate,
            (),
            0,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_action_adaptor(__buf: *const __policy_storage, __args: *mut Isolate) -> bool {
        let func = *(*__buf).__large() as *mut TypedExpectationActionAdaptor<function_3<*mut Isolate>>;
        __invoke_r_3::<
            TypedExpectationActionAdaptor<function_3<*mut Isolate>>,
            *mut Isolate,
            bool,
            TypedExpectationActionAdaptor<function_3<*mut Isolate>>,
            *mut Isolate,
            (),
            0,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_isolate),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_value_serializer_test_with_host_object_closure(
        this: *mut Self,
        __f: *mut ValueSerializerTestWithHostObjectClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ValueSerializerTestWithHostObjectClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_value_serializer_test_with_host_object_closure);
        (*this).__policy = __policy::__create::<ValueSerializerTestWithHostObjectClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ValueSerializerTestWithHostObjectClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectClosure>())
                    as *mut ValueSerializerTestWithHostObjectClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor(
        this: *mut Self,
        __f: *mut OnceActionStdFunctionAdaptor<
            ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_std_function_adaptor_isolate);
        (*this).__policy = __policy::__create::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
            >,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure>, OnceActionStdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure>::new_move(__f));
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure>>()) as *mut OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure>, OnceActionStdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure>::new_move(__f)) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_2(
        this: *mut Self,
        __f: *mut OnceActionStdFunctionAdaptor<
            ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_std_function_adaptor_isolate_2);
        (*this).__policy = __policy::__create::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>, OnceActionStdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>::new_move(__f));
        } else {
            *(*this).__buf.__large() =
                rt::new_at(
                    rt::operator_new(size_of::<
                        OnceActionStdFunctionAdaptor<
                            ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure,
                        >,
                    >())
                        as *mut OnceActionStdFunctionAdaptor<
                            ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure,
                        >,
                    OnceActionStdFunctionAdaptor::<
                        ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure,
                    >::new_move(__f),
                ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_3(
        this: *mut Self,
        __f: *mut OnceActionStdFunctionAdaptor<
            ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_std_function_adaptor_isolate_3);
        (*this).__policy = __policy::__create::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure,
                    >,
                OnceActionStdFunctionAdaptor::<
                    ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure,
                >::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure,
                    >,
                >())
                    as *mut OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure,
                    >,
                OnceActionStdFunctionAdaptor::<
                    ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure,
                >::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_4(
        this: *mut Self,
        __f: *mut OnceActionStdFunctionAdaptor<
            ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_std_function_adaptor_isolate_4);
        (*this).__policy = __policy::__create::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure,
            >,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure,
                    >,
                OnceActionStdFunctionAdaptor::<
                    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure,
                >::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure,
                    >,
                >())
                    as *mut OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure,
                    >,
                OnceActionStdFunctionAdaptor::<
                    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure,
                >::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor(
        this: *mut Self,
        __f: *mut TypedExpectationActionAdaptor<function_3<*mut Isolate>>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TypedExpectationActionAdaptor<function_3<*mut Isolate>>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_action_adaptor);
        (*this).__policy = __policy::__create::<TypedExpectationActionAdaptor<function_3<*mut Isolate>>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TypedExpectationActionAdaptor<function_3<*mut Isolate>>,
                TypedExpectationActionAdaptor::<function_3<*mut Isolate>>::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TypedExpectationActionAdaptor<function_3<*mut Isolate>>>())
                    as *mut TypedExpectationActionAdaptor<function_3<*mut Isolate>>,
                TypedExpectationActionAdaptor::<function_3<*mut Isolate>>::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*mut VectorValueAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorValueAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorBoolAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorBoolAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorI8Allocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorI8Allocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorF64Allocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorF64Allocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorI32Allocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorI32Allocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn __empty_func_2(ret: *mut VectorI32Allocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_2() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_2),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_copy_2(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_2(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn assign_2(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorI32ArrayAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorI32ArrayAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorU8ArrayAllocator16, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorU8ArrayAllocator16, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorSimd128ArrayAllocator2, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorSimd128ArrayAllocator2, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorSimd128ArrayAllocator3, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorSimd128ArrayAllocator3, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorSimd128ArrayAllocator4, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorSimd128ArrayAllocator4, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorStringMapAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorStringMapAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorStringPairAllocatorValue, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorStringPairAllocatorValue, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorI32SetAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorI32SetAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorI32TupleAllocatorI32Tuple, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorI32TupleAllocatorI32Tuple, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorI32TupleAllocatorU8, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorI32TupleAllocatorU8, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorI32TupleAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorI32TupleAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorSimd128ArrayTupleAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorSimd128ArrayTupleAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorI32SetTupleAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorI32SetTupleAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorStringTupleAllocatorString, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorStringTupleAllocatorString, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorStringTupleAllocatorU8, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorStringTupleAllocatorU8, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorStringTupleAllocatorU16, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorStringTupleAllocatorU16, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorStringTupleAllocatorI8Allocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorStringTupleAllocatorI8Allocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorI32VectorTupleAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorI32VectorTupleAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorModuleVectorTupleAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorModuleVectorTupleAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorModuleGraphSpecTupleAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorModuleGraphSpecTupleAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorWasmOpcodeSimd128, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorWasmOpcodeSimd128, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorWasmOpcodeFloat32, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorWasmOpcodeFloat32, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorWasmOpcode, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorWasmOpcode, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorWasmOpcodeFuzzBinopOp, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorWasmOpcodeFuzzBinopOp, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorWasmOpcodeU8, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorWasmOpcodeU8, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorWasmOpcodeI32, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorWasmOpcodeI32, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorGenericKind, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorGenericKind, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorFunctionTypeVariantAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorFunctionTypeVariantAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorNumTypeVariantAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorNumTypeVariantAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorValueVectorAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorValueVectorAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorI32VectorAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorI32VectorAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorU8VectorAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorU8VectorAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorU16VectorAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorU16VectorAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorDriverActionSpecVectorAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorDriverActionSpecVectorAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorEdgeSpecVectorAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorEdgeSpecVectorAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorSourceModuleSpecVectorAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorSourceModuleSpecVectorAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorStmtSpecVectorAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorStmtSpecVectorAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorSyntheticModuleKindVectorAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorSyntheticModuleKindVectorAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorFuzzBinopOpVectorAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorFuzzBinopOpVectorAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorFieldTypeVectorAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorFieldTypeVectorAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorModuleVectorAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorModuleVectorAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorRecursionGroupVectorAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorRecursionGroupVectorAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorSubTypeVectorAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorSubTypeVectorAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorValTypeVectorAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorValTypeVectorAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorWasmType, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorWasmType, p1: *const __policy_storage) { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorU32Allocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorU32Allocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn __empty_func_2(ret: *mut VectorU32Allocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn __empty_func_3(ret: *mut VectorU32Allocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_2() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_2),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_3() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_3),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_copy_2(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_copy_3(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_2(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_3(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn assign_2(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn assign_3(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorU16Allocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorU16Allocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorDefaultExportKind, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorDefaultExportKind, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorDriverActionKind, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorDriverActionKind, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorDriverActionSpecAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorDriverActionSpecAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorEdgeKind, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorEdgeKind, p1: *const __policy_storage) { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorEdgeSpecAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorEdgeSpecAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorModuleGraphSpecAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorModuleGraphSpecAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorOpKind, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorOpKind, p1: *const __policy_storage) { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorSourceModuleSpecAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorSourceModuleSpecAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorStmtSpecAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorStmtSpecAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorSyntheticModuleKindAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorSyntheticModuleKindAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorThenExportSpec, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorThenExportSpec, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorThenSettleKind, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorThenSettleKind, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorWrapperKind, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorWrapperKind, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorFlags, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorFlags, p1: *const __policy_storage) { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorSharedFlag, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorSharedFlag, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorFloat32, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorFloat32, p1: *const __policy_storage) { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorSimd128Allocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorSimd128Allocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorFuzzBinopOpAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorFuzzBinopOpAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorFuzzExtMulPairwiseTree, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorFuzzExtMulPairwiseTree, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorNullability, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorNullability, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorValueTypeAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorValueTypeAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorArrayType, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorArrayType, p1: *const __policy_storage) { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorFieldTypeAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorFieldTypeAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorFunctionTypeAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorFunctionTypeAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorModuleAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorModuleAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorNumTypeAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorNumTypeAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorRecursionGroupAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorRecursionGroupAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorRefType, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorRefType, p1: *const __policy_storage) { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorStructType, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorStructType, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorSubTypeAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorSubTypeAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorValTypeAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: *mut VectorValTypeAllocator, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_60 {
    #[inline]
    pub unsafe fn __empty_func_isolate(
        p1: *const __policy_storage,
        p2: *mut Isolate,
        p3: *mut Local<Object>,
    ) -> Maybe<bool> {
        __throw_bad_function_call_2()
    }

    pub unsafe fn __call_func_plain_value_serializer_test_with_host_object_closure(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_5::<*mut Isolate, Local<Object>, Maybe<bool>, ValueSerializerTestWithHostObjectClosure_2>(
            p0, p1, *p2,
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_5::<
            *mut Isolate,
            Local<Object>,
            Maybe<bool>,
            ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2,
        >(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate_2(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_5::<
            *mut Isolate,
            Local<Object>,
            Maybe<bool>,
            ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2,
        >(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate_3(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_5::<
            *mut Isolate,
            Local<Object>,
            Maybe<bool>,
            ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2,
        >(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate_4(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_5::<
            *mut Isolate,
            Local<Object>,
            Maybe<bool>,
            ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2,
        >(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate_5(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_5::<
            *mut Isolate,
            Local<Object>,
            Maybe<bool>,
            ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4,
        >(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate_6(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_5::<
            *mut Isolate,
            Local<Object>,
            Maybe<bool>,
            ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2,
        >(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate_7(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_5::<
            *mut Isolate,
            Local<Object>,
            Maybe<bool>,
            ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4,
        >(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate_8(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_5::<
            *mut Isolate,
            Local<Object>,
            Maybe<bool>,
            ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure,
        >(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_isolate::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>,
        >(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor_2(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_isolate::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>,
        >(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor_3(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_isolate::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
            >,
        >(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor_4(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_isolate::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
            >,
        >(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_action_adaptor(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_isolate::<TypedExpectationActionAdaptor<function_41>>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_isolate),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_value_serializer_test_with_host_object_closure(
        this: *mut Self,
        __f: *mut ValueSerializerTestWithHostObjectClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ValueSerializerTestWithHostObjectClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_value_serializer_test_with_host_object_closure);
        (*this).__policy = __policy::__create::<ValueSerializerTestWithHostObjectClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ValueSerializerTestWithHostObjectClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectClosure_2>())
                    as *mut ValueSerializerTestWithHostObjectClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_isolate);
        (*this).__policy =
            __policy::__create::<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2>())
                    as *mut ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_2(
        this: *mut Self,
        __f: *mut ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_isolate_2);
        (*this).__policy =
            __policy::__create::<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2>())
                    as *mut ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_3(
        this: *mut Self,
        __f: *mut ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_isolate_3);
        (*this).__policy =
            __policy::__create::<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2>())
                    as *mut ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_4(
        this: *mut Self,
        __f: *mut ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_isolate_4);
        (*this).__policy =
            __policy::__create::<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2>())
                    as *mut ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_5(
        this: *mut Self,
        __f: *mut ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_isolate_5);
        (*this).__policy =
            __policy::__create::<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4>(),
                ) as *mut ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_6(
        this: *mut Self,
        __f: *mut ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_isolate_6);
        (*this).__policy =
            __policy::__create::<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2>(),
                ) as *mut ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_7(
        this: *mut Self,
        __f: *mut ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_isolate_7);
        (*this).__policy =
            __policy::__create::<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4,
                >())
                    as *mut ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_8(
        this: *mut Self,
        __f: *mut ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_isolate_8);
        (*this).__policy = __policy::__create::<
            ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure,
                >())
                    as *mut ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor(
        this: *mut Self,
        __f: *mut OnceActionStdFunctionAdaptor<
            ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor);
        (*this).__policy = __policy::__create::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>, OnceActionStdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>::new_move(__f));
        } else {
            *(*this).__buf.__large() =
                rt::new_at(
                    rt::operator_new(size_of::<
                        OnceActionStdFunctionAdaptor<
                            ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2,
                        >,
                    >())
                        as *mut OnceActionStdFunctionAdaptor<
                            ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2,
                        >,
                    OnceActionStdFunctionAdaptor::<
                        ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2,
                    >::new_move(__f),
                ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_2(
        this: *mut Self,
        __f: *mut OnceActionStdFunctionAdaptor<
            ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor_2);
        (*this).__policy = __policy::__create::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3,
                    >,
                OnceActionStdFunctionAdaptor::<
                    ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3,
                >::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3,
                    >,
                >())
                    as *mut OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3,
                    >,
                OnceActionStdFunctionAdaptor::<
                    ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3,
                >::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_3(
        this: *mut Self,
        __f: *mut OnceActionStdFunctionAdaptor<
            ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor_3);
        (*this).__policy = __policy::__create::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
            >,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
                    >,
                OnceActionStdFunctionAdaptor::<
                    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
                >::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
                    >,
                >())
                    as *mut OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
                    >,
                OnceActionStdFunctionAdaptor::<
                    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
                >::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_4(
        this: *mut Self,
        __f: *mut OnceActionStdFunctionAdaptor<
            ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor_4);
        (*this).__policy = __policy::__create::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
            >,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
                    >,
                OnceActionStdFunctionAdaptor::<
                    ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
                >::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
                    >,
                >())
                    as *mut OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
                    >,
                OnceActionStdFunctionAdaptor::<
                    ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
                >::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor(this: *mut Self, __f: *mut TypedExpectationActionAdaptor<function_41>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TypedExpectationActionAdaptor<function_41>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_action_adaptor);
        (*this).__policy = __policy::__create::<TypedExpectationActionAdaptor<function_41>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TypedExpectationActionAdaptor<function_41>,
                TypedExpectationActionAdaptor::<function_41>::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TypedExpectationActionAdaptor<function_41>>())
                    as *mut TypedExpectationActionAdaptor<function_41>,
                TypedExpectationActionAdaptor::<function_41>::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_61 {
    #[inline]
    pub unsafe fn __empty_func_isolate(
        p1: *const __policy_storage,
        p2: *mut Isolate,
        p3: *mut Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn __call_func_u32_maybe_impl_ignore_args(
        __buf: *const __policy_storage,
        mut __args: *mut Isolate,
        __args_3: *mut Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        let func = *(*__buf).__large() as *mut IgnoreArgs<ReturnActionImplU32>;
        __invoke_r_ref_2::<
            *mut IgnoreArgs<ReturnActionImplU32>,
            *mut *mut Isolate,
            *mut Local<SharedArrayBuffer>,
            Maybe<u32>,
            IgnoreArgs<ReturnActionImplU32>,
            *mut Isolate,
            Local<SharedArrayBuffer>,
        >(func, &raw mut __args, __args_3)
    }

    #[inline]
    pub unsafe fn __call_func_u32_maybe_once_impl_ignore_incoming_arguments_std_function_adaptor(
        __buf: *const __policy_storage,
        mut __args: *mut Isolate,
        __args_3: *mut Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        let func = *(*__buf).__large()
            as *mut OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArguments<ReturnActionOnceImplU32>>;
        __invoke_r_ref_2::<
            OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArguments<ReturnActionOnceImplU32>>,
            *mut *mut Isolate,
            *mut Local<SharedArrayBuffer>,
            Maybe<u32>,
            OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArguments<ReturnActionOnceImplU32>>,
            *mut Isolate,
            Local<SharedArrayBuffer>,
        >(*func, &raw mut __args, __args_3)
    }

    pub unsafe fn __call_func_plain_action_adaptor(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        Self::__call_func_isolate::<TypedExpectationActionAdaptor<function_42>>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_isolate),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_u32_maybe_impl_ignore_args(
        this: *mut Self,
        __f: *mut IgnoreArgs<ReturnActionImplU32>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const IgnoreArgs<ReturnActionImplU32>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_u32_maybe_impl_ignore_args);
        (*this).__policy = __policy::__create::<IgnoreArgs<ReturnActionImplU32>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut IgnoreArgs<ReturnActionImplU32>,
                IgnoreArgs::<ReturnActionImplU32>::new_move(*__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<IgnoreArgs<ReturnActionImplU32>>()) as *mut IgnoreArgs<ReturnActionImplU32>,
                IgnoreArgs::<ReturnActionImplU32>::new_move(*__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_u32_maybe_once_impl_ignore_incoming_arguments_std_function_adaptor(
        this: *mut Self,
        __f: *mut OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArguments<ReturnActionOnceImplU32>>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArguments<ReturnActionOnceImplU32>>>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_u32_maybe_once_impl_ignore_incoming_arguments_std_function_adaptor);
        (*this).__policy = __policy::__create::<
            OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArguments<ReturnActionOnceImplU32>>,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArguments<ReturnActionOnceImplU32>>,
                OnceActionStdFunctionAdaptor::<OnceActionIgnoreIncomingArguments<ReturnActionOnceImplU32>>::new_move(
                    __f,
                ),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArguments<ReturnActionOnceImplU32>>,
                >())
                    as *mut OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArguments<ReturnActionOnceImplU32>>,
                OnceActionStdFunctionAdaptor::<OnceActionIgnoreIncomingArguments<ReturnActionOnceImplU32>>::new_move(
                    __f,
                ),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor(this: *mut Self, __f: *mut TypedExpectationActionAdaptor<function_42>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TypedExpectationActionAdaptor<function_42>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_action_adaptor);
        (*this).__policy = __policy::__create::<TypedExpectationActionAdaptor<function_42>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TypedExpectationActionAdaptor<function_42>,
                TypedExpectationActionAdaptor::<function_42>::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TypedExpectationActionAdaptor<function_42>>())
                    as *mut TypedExpectationActionAdaptor<function_42>,
                TypedExpectationActionAdaptor::<function_42>::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_62 {
    #[inline]
    pub unsafe fn __empty_func_isolate(p1: *const __policy_storage, p2: *mut Isolate) -> MaybeLocal<Object> {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_isolate(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> MaybeLocal<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure;
        __invoke_r_move_2::<
            *mut ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure,
            *mut Isolate,
            MaybeLocal<Object>,
            Local<Object>,
            Object,
            ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_isolate_2(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> MaybeLocal<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure;
        __invoke_r_move_2::<
            *mut ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure,
            *mut Isolate,
            MaybeLocal<Object>,
            Local<Object>,
            Object,
            ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_isolate_3(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> MaybeLocal<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure;
        __invoke_r_move_2::<
            *mut ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure,
            *mut Isolate,
            MaybeLocal<Object>,
            Local<Object>,
            Object,
            ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_isolate_4(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> MaybeLocal<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure;
        __invoke_r_move_2::<
            *mut ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure,
            *mut Isolate,
            MaybeLocal<Object>,
            Local<Object>,
            Object,
            ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_isolate_5(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> MaybeLocal<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure;
        __invoke_r_move_2::<
            *mut ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure,
            *mut Isolate,
            MaybeLocal<Object>,
            Local<Object>,
            Object,
            ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor_isolate(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> MaybeLocal<Object> {
        let func = *(*__buf).__large()
            as *mut OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure,
            >;
        __invoke_r_move_2::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>,
            *mut Isolate,
            MaybeLocal<Object>,
            Local<Object>,
            Object,
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor_isolate_2(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> MaybeLocal<Object> {
        let func = *(*__buf).__large()
            as *mut OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2,
            >;
        __invoke_r_move_2::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>,
            *mut Isolate,
            MaybeLocal<Object>,
            Local<Object>,
            Object,
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor_isolate_3(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> MaybeLocal<Object> {
        let func = *(*__buf).__large()
            as *mut OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
            >;
        __invoke_r_move_2::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
            >,
            *mut Isolate,
            MaybeLocal<Object>,
            Local<Object>,
            Object,
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
            >,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor_isolate_4(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> MaybeLocal<Object> {
        let func = *(*__buf).__large()
            as *mut OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
            >;
        __invoke_r_move_2::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
            >,
            *mut Isolate,
            MaybeLocal<Object>,
            Local<Object>,
            Object,
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
            >,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_action_adaptor(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> MaybeLocal<Object> {
        let func = *(*__buf).__large() as *mut TypedExpectationActionAdaptor<function_43>;
        __invoke_r_3::<
            TypedExpectationActionAdaptor<function_43>,
            *mut Isolate,
            MaybeLocal<Object>,
            TypedExpectationActionAdaptor<function_43>,
            *mut Isolate,
            (),
            0,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_isolate),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_isolate);
        (*this).__policy = __policy::__create::<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure>())
                    as *mut ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_2(
        this: *mut Self,
        __f: *mut ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_isolate_2);
        (*this).__policy = __policy::__create::<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure>())
                    as *mut ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_3(
        this: *mut Self,
        __f: *mut ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_isolate_3);
        (*this).__policy = __policy::__create::<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure>())
                    as *mut ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_4(
        this: *mut Self,
        __f: *mut ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_isolate_4);
        (*this).__policy =
            __policy::__create::<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure>())
                    as *mut ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_5(
        this: *mut Self,
        __f: *mut ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_isolate_5);
        (*this).__policy =
            __policy::__create::<ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure>())
                    as *mut ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor(
        this: *mut Self,
        __f: *mut OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_std_function_adaptor_isolate);
        (*this).__policy = __policy::__create::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>, OnceActionStdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>::new_move(__f));
        } else {
            *(*this).__buf.__large() =
                rt::new_at(
                    rt::operator_new(size_of::<
                        OnceActionStdFunctionAdaptor<
                            ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure,
                        >,
                    >())
                        as *mut OnceActionStdFunctionAdaptor<
                            ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure,
                        >,
                    OnceActionStdFunctionAdaptor::<
                        ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure,
                    >::new_move(__f),
                ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_2(
        this: *mut Self,
        __f: *mut OnceActionStdFunctionAdaptor<
            ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_std_function_adaptor_isolate_2);
        (*this).__policy = __policy::__create::<
            OnceActionStdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2,
                    >,
                OnceActionStdFunctionAdaptor::<
                    ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2,
                >::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2,
                    >,
                >())
                    as *mut OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2,
                    >,
                OnceActionStdFunctionAdaptor::<
                    ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2,
                >::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_3(
        this: *mut Self,
        __f: *mut OnceActionStdFunctionAdaptor<
            ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_std_function_adaptor_isolate_3);
        (*this).__policy = __policy::__create::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
            >,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
                    >,
                OnceActionStdFunctionAdaptor::<
                    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
                >::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
                    >,
                >())
                    as *mut OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
                    >,
                OnceActionStdFunctionAdaptor::<
                    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
                >::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_4(
        this: *mut Self,
        __f: *mut OnceActionStdFunctionAdaptor<
            ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_std_function_adaptor_isolate_4);
        (*this).__policy = __policy::__create::<
            OnceActionStdFunctionAdaptor<
                ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
            >,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
                    >,
                OnceActionStdFunctionAdaptor::<
                    ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
                >::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
                    >,
                >())
                    as *mut OnceActionStdFunctionAdaptor<
                        ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
                    >,
                OnceActionStdFunctionAdaptor::<
                    ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
                >::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor(this: *mut Self, __f: *mut TypedExpectationActionAdaptor<function_43>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TypedExpectationActionAdaptor<function_43>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_action_adaptor);
        (*this).__policy = __policy::__create::<TypedExpectationActionAdaptor<function_43>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TypedExpectationActionAdaptor<function_43>,
                TypedExpectationActionAdaptor::<function_43>::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TypedExpectationActionAdaptor<function_43>>())
                    as *mut TypedExpectationActionAdaptor<function_43>,
                TypedExpectationActionAdaptor::<function_43>::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_63 {
    #[inline]
    pub unsafe fn __empty_func_isolate(
        p1: *const __policy_storage,
        p2: *mut Isolate,
        p3: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn __call_func_shared_array_buffer(
        __buf: *const __policy_storage,
        mut __args: *mut Isolate,
        mut __args_3: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        let func = *(*__buf).__large() as *mut IgnoreArgs<ReturnActionImplSharedArrayBuffer>;
        __invoke_r_ref_2::<
            *mut IgnoreArgs<ReturnActionImplSharedArrayBuffer>,
            *mut *mut Isolate,
            *mut u32,
            MaybeLocal<SharedArrayBuffer>,
            IgnoreArgs<ReturnActionImplSharedArrayBuffer>,
            *mut Isolate,
            u32,
        >(func, &raw mut __args, &raw mut __args_3)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor_isolate_u32(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        let func = *(*__buf).__large() as *mut OnceActionStdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>;
        __invoke_r_ref_2::<OnceActionStdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>, *mut Isolate, u32, MaybeLocal<SharedArrayBuffer>, OnceActionStdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>, *mut Isolate, u32>(*func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn __call_func_action_adaptor(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        let func = *(*__buf).__large() as *mut TypedExpectationActionAdaptor<function_44>;
        __invoke_r_ref_2::<
            TypedExpectationActionAdaptor<function_44>,
            *mut Isolate,
            u32,
            MaybeLocal<SharedArrayBuffer>,
            TypedExpectationActionAdaptor<function_44>,
            *mut Isolate,
            u32,
        >(*func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_isolate),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_shared_array_buffer(
        this: *mut Self,
        __f: *mut IgnoreArgs<ReturnActionImplSharedArrayBuffer>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const IgnoreArgs<ReturnActionImplSharedArrayBuffer>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_shared_array_buffer);
        (*this).__policy = __policy::__create::<IgnoreArgs<ReturnActionImplSharedArrayBuffer>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut IgnoreArgs<ReturnActionImplSharedArrayBuffer>,
                IgnoreArgs::<ReturnActionImplSharedArrayBuffer>::new_move(*__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<IgnoreArgs<ReturnActionImplSharedArrayBuffer>>())
                    as *mut IgnoreArgs<ReturnActionImplSharedArrayBuffer>,
                IgnoreArgs::<ReturnActionImplSharedArrayBuffer>::new_move(*__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor(
        this: *mut Self,
        __f: *mut OnceActionStdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const OnceActionStdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_std_function_adaptor_isolate_u32);
        (*this).__policy = __policy::__create::<OnceActionStdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut OnceActionStdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>, OnceActionStdFunctionAdaptor::<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>::new_move(__f));
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<OnceActionStdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>>()) as *mut OnceActionStdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>, OnceActionStdFunctionAdaptor::<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>::new_move(__f)) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor(this: *mut Self, __f: *mut TypedExpectationActionAdaptor<function_44>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TypedExpectationActionAdaptor<function_44>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_action_adaptor);
        (*this).__policy = __policy::__create::<TypedExpectationActionAdaptor<function_44>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TypedExpectationActionAdaptor<function_44>,
                TypedExpectationActionAdaptor::<function_44>::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TypedExpectationActionAdaptor<function_44>>())
                    as *mut TypedExpectationActionAdaptor<function_44>,
                TypedExpectationActionAdaptor::<function_44>::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_114 {
    #[inline]
    pub unsafe fn __empty_func_node(p1: *const __policy_storage, p2: *mut Node) -> Reduction {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn __call_func_reduction(__buf: *const __policy_storage, mut __args: *mut Node) -> Reduction {
        let func = *(*__buf).__large() as *mut OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsReduction>;
        __invoke_r_3::<
            OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsReduction>,
            *mut *mut Node,
            Reduction,
            OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsReduction>,
            *mut Node,
            (),
            0,
        >(*func, &raw mut __args)
    }

    #[inline]
    pub unsafe fn __call_func_action_adaptor(__buf: *const __policy_storage, __args: *mut Node) -> Reduction {
        let func = *(*__buf).__large() as *mut TypedExpectationActionAdaptor_2;
        __invoke_r_3::<
            TypedExpectationActionAdaptor_2,
            *mut Node,
            Reduction,
            TypedExpectationActionAdaptor_2,
            *mut Node,
            (),
            0,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_node),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduction(
        this: *mut Self,
        __f: *mut OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsReduction>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsReduction>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduction);
        (*this).__policy =
            __policy::__create::<OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsReduction>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsReduction>,
                OnceActionStdFunctionAdaptor::<OnceActionIgnoreIncomingArgumentsReduction>::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsReduction>>())
                    as *mut OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsReduction>,
                OnceActionStdFunctionAdaptor::<OnceActionIgnoreIncomingArgumentsReduction>::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor(this: *mut Self, __f: *mut TypedExpectationActionAdaptor_2) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TypedExpectationActionAdaptor_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_action_adaptor);
        (*this).__policy = __policy::__create::<TypedExpectationActionAdaptor_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TypedExpectationActionAdaptor_2,
                TypedExpectationActionAdaptor_2::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TypedExpectationActionAdaptor_2>()) as *mut TypedExpectationActionAdaptor_2,
                TypedExpectationActionAdaptor_2::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut GCConfig)> {
    #[inline]
    pub unsafe fn __empty_func_gc_config(p1: *const __policy_storage, p2: *mut GCConfig) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_gc_config),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, f64)> {
    #[inline]
    pub unsafe fn __empty_func_f64(p1: *const __policy_storage, p2: f64) { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_f64),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }
}

impl __policy_func_128 {
    #[inline]
    pub unsafe fn __empty_func_task(p1: *const __policy_storage, p2: *mut UniquePtrTask, p3: *const SourceLocation) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_task),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, usize)> {
    #[inline]
    pub unsafe fn __empty_func_usize(p1: *const __policy_storage, p2: usize) { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_usize(__buf: *const __policy_storage, __args: usize) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure;
        __invoke_r_void_3::<
            *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure,
            usize,
            SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure,
            usize,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_usize_2(__buf: *const __policy_storage, __args: usize) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2;
        __invoke_r_void_3::<
            *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2,
            usize,
            SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2,
            usize,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_usize),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_usize);
        (*this).__policy = __policy::__create::<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure>())
                    as *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_2(
        this: *mut Self,
        __f: *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_usize_2);
        (*this).__policy = __policy::__create::<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2>())
                    as *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Node)> {
    #[inline]
    pub unsafe fn __empty_func_node(p1: *const __policy_storage, p2: *mut Node) { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_node),
            __policy: __policy::__create_empty_2(),
        }
    }
}

impl __policy_func_166 {
    #[inline]
    pub unsafe fn __empty_func_node(p1: *const __policy_storage, p2: *mut Node, p3: *mut Node) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_node),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_168 {
    #[inline]
    pub unsafe fn __empty_func_node(
        p1: *const __policy_storage,
        p2: *mut Node,
        p3: *mut Node,
        p4: *mut Node,
        p5: *mut Node,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_node),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_8 {
    #[inline]
    pub unsafe fn __call_func_closure_fuzz_binop_op(
        __buf: *const __policy_storage,
        __args: *const VectorFuzzBinopOpAllocator,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Closure;
        __invoke_r_3::<
            *mut Closure,
            *const VectorFuzzBinopOpAllocator,
            bool,
            Closure,
            *const VectorFuzzBinopOpAllocator,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn construct_from_closure(this: *mut Self, __f: *mut Closure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const Closure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_closure_fuzz_binop_op);
        (*this).__policy = __policy::__create::<Closure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut Closure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<Closure>());
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_9 {
    pub unsafe fn __call_func_plain_arbitrary_flags_closure(
        p0: *const __policy_storage,
        p1: *const FlagsPropertyHandlerFlags,
    ) -> bool {
        Self::__call_func::<FlagsPropertyHandlerFlags, ArbitraryFlagsClosure_2, *const FlagsPropertyHandlerFlags, (), 0>(
            p0, *p1,
        )
    }

    #[inline]
    pub unsafe fn construct_from_arbitrary_flags_closure(this: *mut Self, __f: *mut ArbitraryFlagsClosure_2) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ArbitraryFlagsClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_arbitrary_flags_closure);
        (*this).__policy = __policy::__create::<ArbitraryFlagsClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ArbitraryFlagsClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ArbitraryFlagsClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_11 {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_graph(__buf: *const __policy_storage, __args: *const Graph) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut RunWasmSimdTestRunWasmTurbofanRegressStoreInfoCompareCollisionTestTestBodyClosure;
        __invoke_r_3::<
            *mut RunWasmSimdTestRunWasmTurbofanRegressStoreInfoCompareCollisionTestTestBodyClosure,
            *const Graph,
            bool,
            RunWasmSimdTestRunWasmTurbofanRegressStoreInfoCompareCollisionTestTestBodyClosure,
            *const Graph,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_graph_2(__buf: *const __policy_storage, __args: *const Graph) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure;
        __invoke_r_3::<
            *mut RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure,
            *const Graph,
            bool,
            RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure,
            *const Graph,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_fn(__buf: *const __policy_storage, __args: *const Graph) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Option<unsafe fn(*const Graph) -> bool>;
        __invoke_r_3::<
            Option<unsafe fn(*const Graph) -> bool>,
            *const Graph,
            bool,
            Option<unsafe fn(*const Graph) -> bool>,
            *const Graph,
            (),
            0,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut RunWasmSimdTestRunWasmTurbofanRegressStoreInfoCompareCollisionTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmSimdTestRunWasmTurbofanRegressStoreInfoCompareCollisionTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_graph);
        (*this).__policy =
            __policy::__create::<RunWasmSimdTestRunWasmTurbofanRegressStoreInfoCompareCollisionTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small
                as *mut RunWasmSimdTestRunWasmTurbofanRegressStoreInfoCompareCollisionTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<
                RunWasmSimdTestRunWasmTurbofanRegressStoreInfoCompareCollisionTestTestBodyClosure,
            >());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_2(
        this: *mut Self,
        __f: *mut RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_graph_2);
        (*this).__policy =
            __policy::__create::<RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small
                as *mut RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_fn(this: *mut Self, __f: Option<unsafe fn(*const Graph) -> bool>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null_fn::<*const Graph>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_fn);
        (*this).__policy = __policy::__create::<Option<unsafe fn(*const Graph) -> bool>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut Option<unsafe fn(*const Graph) -> bool>, __f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(*const Graph) -> bool>>())
                    as *mut Option<unsafe fn(*const Graph) -> bool>,
                __f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_16 {
    pub unsafe fn __call_func_plain_read_files_from_directory_closure(
        p0: *const __policy_storage,
        p1: *mut basic_string_view<i8, CharTraitsI8>,
    ) -> bool {
        Self::__call_func::<
            basic_string_view<i8, CharTraitsI8>,
            ReadFilesFromDirectoryClosure,
            basic_string_view<i8, CharTraitsI8>,
            (),
            0,
        >(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_read_files_from_directory_closure(
        this: *mut Self,
        __f: *mut ReadFilesFromDirectoryClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ReadFilesFromDirectoryClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_read_files_from_directory_closure);
        (*this).__policy = __policy::__create::<ReadFilesFromDirectoryClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ReadFilesFromDirectoryClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ReadFilesFromDirectoryClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_26 {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_f64(__buf: *const __policy_storage, __args: f64, __args_3: f64) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure;
        __invoke_r_ref_2::<
            *mut CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure,
            f64,
            f64,
            f64,
            CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure,
            f64,
            f64,
        >(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_f64);
        (*this).__policy =
            __policy::__create::<CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small
                as *mut CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }
}

impl __policy_func_27 {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_f32(__buf: *const __policy_storage, __args: f32) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure;
        __invoke_r_3::<
            *mut CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure,
            f32,
            f64,
            CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure,
            f32,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_f32);
        (*this).__policy = __policy::__create::<CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_28 {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_i32(
        __buf: *const __policy_storage,
        __args: i32,
        __args_3: isize,
        __args_4: f32,
        __args_5: f64,
    ) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure;
        __invoke_r_2::<CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure, i32, isize, f32, f64, f64>(
            func, __args, __args_3, __args_4, __args_5,
        )
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_i32);
        (*this).__policy = __policy::__create::<CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_29 {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_isize(__buf: *const __policy_storage, __args: isize) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure;
        __invoke_r_3::<
            *mut CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure,
            isize,
            f64,
            CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure,
            isize,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_isize);
        (*this).__policy = __policy::__create::<CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_31 {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_i32(__buf: *const __policy_storage, __args: i32) -> i32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure;
        __invoke_r_3::<
            *mut CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure,
            i32,
            i32,
            CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure,
            i32,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_i32);
        (*this).__policy = __policy::__create::<CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }
}

impl __policy_func_32 {
    #[inline]
    pub unsafe fn __call_func_fn(__buf: *const __policy_storage, __args: i32, __args_3: i32) -> i32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Option<unsafe fn(i32, i32) -> i32>;
        __invoke_r_ref_2::<
            Option<unsafe fn(i32, i32) -> i32>,
            i32,
            i32,
            i32,
            Option<unsafe fn(i32, i32) -> i32>,
            i32,
            i32,
        >(*func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn construct_from_fn(this: *mut Self, __f: Option<unsafe fn(i32, i32) -> i32>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null_fn_2::<i32, i32, i32>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_fn);
        (*this).__policy = __policy::__create::<Option<unsafe fn(i32, i32) -> i32>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut Option<unsafe fn(i32, i32) -> i32>, __f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(i32, i32) -> i32>>())
                    as *mut Option<unsafe fn(i32, i32) -> i32>,
                __f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_33 {
    #[inline]
    pub unsafe fn __call_func_run_wasm_i32_add_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI32AddOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI32AddOnDifferentRegistersClosure, i32, i32, *mut bool, i32>(
            func, __args, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i32_sub_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI32SubOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI32SubOnDifferentRegistersClosure, i32, i32, *mut bool, i32>(
            func, __args, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i32_mul_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI32MulOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI32MulOnDifferentRegistersClosure, i32, i32, *mut bool, i32>(
            func, __args, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i32_shl_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI32ShlOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI32ShlOnDifferentRegistersClosure, i32, i32, *mut bool, i32>(
            func, __args, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i32_shr_s_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI32ShrSOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI32ShrSOnDifferentRegistersClosure, i32, i32, *mut bool, i32>(
            func, __args, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i32_shr_u_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI32ShrUOnDifferentRegistersClosure;
        __invoke_r_i32(func, __args, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i32_div_s_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI32DivSOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI32DivSOnDifferentRegistersClosure, i32, i32, *mut bool, i32>(
            func, __args, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i32_div_u_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI32DivUOnDifferentRegistersClosure;
        type_traits::__invoke_r_i32::<RunWasmI32DivUOnDifferentRegistersClosure>(func, __args, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i32_rem_s_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI32RemSOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI32RemSOnDifferentRegistersClosure, i32, i32, *mut bool, i32>(
            func, __args, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i32_rem_u_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI32RemUOnDifferentRegistersClosure;
        type_traits::__invoke_r_i32::<RunWasmI32RemUOnDifferentRegistersClosure>(func, __args, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i32_add_on_different_registers_closure(
        this: *mut Self,
        __f: *mut RunWasmI32AddOnDifferentRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmI32AddOnDifferentRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_i32_add_on_different_registers_closure);
        (*this).__policy = __policy::__create::<RunWasmI32AddOnDifferentRegistersClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI32AddOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI32AddOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i32_sub_on_different_registers_closure(
        this: *mut Self,
        __f: *mut RunWasmI32SubOnDifferentRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmI32SubOnDifferentRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_i32_sub_on_different_registers_closure);
        (*this).__policy = __policy::__create::<RunWasmI32SubOnDifferentRegistersClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI32SubOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI32SubOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i32_mul_on_different_registers_closure(
        this: *mut Self,
        __f: *mut RunWasmI32MulOnDifferentRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmI32MulOnDifferentRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_i32_mul_on_different_registers_closure);
        (*this).__policy = __policy::__create::<RunWasmI32MulOnDifferentRegistersClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI32MulOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI32MulOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i32_shl_on_different_registers_closure(
        this: *mut Self,
        __f: *mut RunWasmI32ShlOnDifferentRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmI32ShlOnDifferentRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_i32_shl_on_different_registers_closure);
        (*this).__policy = __policy::__create::<RunWasmI32ShlOnDifferentRegistersClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI32ShlOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI32ShlOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i32_shr_s_on_different_registers_closure(
        this: *mut Self,
        __f: *mut RunWasmI32ShrSOnDifferentRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmI32ShrSOnDifferentRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_i32_shr_s_on_different_registers_closure);
        (*this).__policy = __policy::__create::<RunWasmI32ShrSOnDifferentRegistersClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI32ShrSOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI32ShrSOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i32_shr_u_on_different_registers_closure(
        this: *mut Self,
        __f: *mut RunWasmI32ShrUOnDifferentRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmI32ShrUOnDifferentRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_i32_shr_u_on_different_registers_closure);
        (*this).__policy = __policy::__create::<RunWasmI32ShrUOnDifferentRegistersClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI32ShrUOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI32ShrUOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i32_div_s_on_different_registers_closure(
        this: *mut Self,
        __f: *mut RunWasmI32DivSOnDifferentRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmI32DivSOnDifferentRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_i32_div_s_on_different_registers_closure);
        (*this).__policy = __policy::__create::<RunWasmI32DivSOnDifferentRegistersClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI32DivSOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI32DivSOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i32_div_u_on_different_registers_closure(
        this: *mut Self,
        __f: *mut RunWasmI32DivUOnDifferentRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmI32DivUOnDifferentRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_i32_div_u_on_different_registers_closure);
        (*this).__policy = __policy::__create::<RunWasmI32DivUOnDifferentRegistersClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI32DivUOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI32DivUOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i32_rem_s_on_different_registers_closure(
        this: *mut Self,
        __f: *mut RunWasmI32RemSOnDifferentRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmI32RemSOnDifferentRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_i32_rem_s_on_different_registers_closure);
        (*this).__policy = __policy::__create::<RunWasmI32RemSOnDifferentRegistersClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI32RemSOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI32RemSOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i32_rem_u_on_different_registers_closure(
        this: *mut Self,
        __f: *mut RunWasmI32RemUOnDifferentRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmI32RemUOnDifferentRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_i32_rem_u_on_different_registers_closure);
        (*this).__policy = __policy::__create::<RunWasmI32RemUOnDifferentRegistersClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI32RemUOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI32RemUOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_34 {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_f64(__buf: *const __policy_storage, __args: f64) -> isize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure;
        __invoke_r_3::<
            *mut CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure,
            f64,
            isize,
            CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure,
            f64,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_f64);
        (*this).__policy = __policy::__create::<CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_36 {
    #[inline]
    pub unsafe fn __call_func_run_wasm_i64_add_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI64AddOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI64AddOnDifferentRegistersClosure, isize, isize, *mut bool, isize>(
            func, __args, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i64_sub_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI64SubOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI64SubOnDifferentRegistersClosure, isize, isize, *mut bool, isize>(
            func, __args, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i64_mul_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI64MulOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI64MulOnDifferentRegistersClosure, isize, isize, *mut bool, isize>(
            func, __args, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i64_shl_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI64ShlOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI64ShlOnDifferentRegistersClosure, isize, isize, *mut bool, isize>(
            func, __args, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i64_shr_s_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI64ShrSOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI64ShrSOnDifferentRegistersClosure, isize, isize, *mut bool, isize>(
            func, __args, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i64_shr_u_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI64ShrUOnDifferentRegistersClosure;
        __invoke_r_isize(func, __args, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i64_div_s_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI64DivSOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI64DivSOnDifferentRegistersClosure, isize, isize, *mut bool, isize>(
            func, __args, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i64_div_u_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI64DivUOnDifferentRegistersClosure;
        __invoke_r_isize_ref::<RunWasmI64DivUOnDifferentRegistersClosure>(func, __args, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i64_rem_s_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI64RemSOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI64RemSOnDifferentRegistersClosure, isize, isize, *mut bool, isize>(
            func, __args, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i64_rem_u_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI64RemUOnDifferentRegistersClosure;
        __invoke_r_isize_ref::<RunWasmI64RemUOnDifferentRegistersClosure>(func, __args, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i64_add_on_different_registers_closure(
        this: *mut Self,
        __f: *mut RunWasmI64AddOnDifferentRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmI64AddOnDifferentRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_i64_add_on_different_registers_closure);
        (*this).__policy = __policy::__create::<RunWasmI64AddOnDifferentRegistersClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI64AddOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI64AddOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i64_sub_on_different_registers_closure(
        this: *mut Self,
        __f: *mut RunWasmI64SubOnDifferentRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmI64SubOnDifferentRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_i64_sub_on_different_registers_closure);
        (*this).__policy = __policy::__create::<RunWasmI64SubOnDifferentRegistersClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI64SubOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI64SubOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i64_mul_on_different_registers_closure(
        this: *mut Self,
        __f: *mut RunWasmI64MulOnDifferentRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmI64MulOnDifferentRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_i64_mul_on_different_registers_closure);
        (*this).__policy = __policy::__create::<RunWasmI64MulOnDifferentRegistersClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI64MulOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI64MulOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i64_shl_on_different_registers_closure(
        this: *mut Self,
        __f: *mut RunWasmI64ShlOnDifferentRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmI64ShlOnDifferentRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_i64_shl_on_different_registers_closure);
        (*this).__policy = __policy::__create::<RunWasmI64ShlOnDifferentRegistersClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI64ShlOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI64ShlOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i64_shr_s_on_different_registers_closure(
        this: *mut Self,
        __f: *mut RunWasmI64ShrSOnDifferentRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmI64ShrSOnDifferentRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_i64_shr_s_on_different_registers_closure);
        (*this).__policy = __policy::__create::<RunWasmI64ShrSOnDifferentRegistersClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI64ShrSOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI64ShrSOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i64_shr_u_on_different_registers_closure(
        this: *mut Self,
        __f: *mut RunWasmI64ShrUOnDifferentRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmI64ShrUOnDifferentRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_i64_shr_u_on_different_registers_closure);
        (*this).__policy = __policy::__create::<RunWasmI64ShrUOnDifferentRegistersClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI64ShrUOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI64ShrUOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i64_div_s_on_different_registers_closure(
        this: *mut Self,
        __f: *mut RunWasmI64DivSOnDifferentRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmI64DivSOnDifferentRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_i64_div_s_on_different_registers_closure);
        (*this).__policy = __policy::__create::<RunWasmI64DivSOnDifferentRegistersClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI64DivSOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI64DivSOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i64_div_u_on_different_registers_closure(
        this: *mut Self,
        __f: *mut RunWasmI64DivUOnDifferentRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmI64DivUOnDifferentRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_i64_div_u_on_different_registers_closure);
        (*this).__policy = __policy::__create::<RunWasmI64DivUOnDifferentRegistersClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI64DivUOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI64DivUOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i64_rem_s_on_different_registers_closure(
        this: *mut Self,
        __f: *mut RunWasmI64RemSOnDifferentRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmI64RemSOnDifferentRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_i64_rem_s_on_different_registers_closure);
        (*this).__policy = __policy::__create::<RunWasmI64RemSOnDifferentRegistersClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI64RemSOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI64RemSOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_i64_rem_u_on_different_registers_closure(
        this: *mut Self,
        __f: *mut RunWasmI64RemUOnDifferentRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmI64RemUOnDifferentRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_i64_rem_u_on_different_registers_closure);
        (*this).__policy = __policy::__create::<RunWasmI64RemUOnDifferentRegistersClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI64RemUOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI64RemUOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_37 {
    #[inline]
    pub unsafe fn __call_func_fn(__buf: *const __policy_storage, __args: i16, __args_3: i16) -> i16 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Option<unsafe fn(i16, i16) -> i16>;
        __invoke_r_ref_2::<
            Option<unsafe fn(i16, i16) -> i16>,
            i16,
            i16,
            i16,
            Option<unsafe fn(i16, i16) -> i16>,
            i16,
            i16,
        >(*func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn construct_from_fn(this: *mut Self, __f: Option<unsafe fn(i16, i16) -> i16>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null_fn_2::<i16, i16, i16>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_fn);
        (*this).__policy = __policy::__create::<Option<unsafe fn(i16, i16) -> i16>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut Option<unsafe fn(i16, i16) -> i16>, __f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(i16, i16) -> i16>>())
                    as *mut Option<unsafe fn(i16, i16) -> i16>,
                __f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_57 {
    #[inline]
    pub unsafe fn __call_func_u32_plus(__buf: *const __policy_storage, __args: u32, __args_3: u32) -> u32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut plus<u32>;
        __invoke_r_ref_2::<plus<u32>, u32, u32, u32, plus<u32>, u32, u32>(*func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn construct_from_u32_plus(this: *mut Self, __f: plus<u32>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<plus<u32>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_u32_plus);
        (*this).__policy = __policy::__create::<plus<u32>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut plus<u32>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<plus<u32>>());
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> usize> {
    #[inline]
    pub unsafe fn __call_func_usize_once_impl_std_function_adaptor(__buf: *const __policy_storage) -> usize {
        let func = *(*__buf).__large() as *mut OnceActionStdFunctionAdaptorUsize;
        __invoke_r::<OnceActionStdFunctionAdaptorUsize, usize, OnceActionStdFunctionAdaptorUsize>(*func)
    }

    #[inline]
    pub unsafe fn __call_func_usize_impl(__buf: *const __policy_storage) -> usize {
        let func = *(*__buf).__large() as *mut ReturnActionImpl<i32, usize>;
        __invoke_r::<ReturnActionImpl<i32, usize>, usize, ReturnActionImpl<i32, usize>>(*func)
    }

    #[inline]
    pub unsafe fn __call_func_action_adaptor(__buf: *const __policy_storage) -> usize {
        let func = *(*__buf).__large() as *mut TypedExpectationActionAdaptor<function_2<usize>>;
        __invoke_r::<
            TypedExpectationActionAdaptor<function_2<usize>>,
            usize,
            TypedExpectationActionAdaptor<function_2<usize>>,
        >(*func)
    }

    #[inline]
    pub unsafe fn construct_from_usize_once_impl_std_function_adaptor(
        this: *mut Self,
        __f: *mut OnceActionStdFunctionAdaptorUsize,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const OnceActionStdFunctionAdaptorUsize>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_usize_once_impl_std_function_adaptor);
        (*this).__policy = __policy::__create::<OnceActionStdFunctionAdaptorUsize>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut OnceActionStdFunctionAdaptorUsize,
                OnceActionStdFunctionAdaptorUsize::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<OnceActionStdFunctionAdaptorUsize>())
                    as *mut OnceActionStdFunctionAdaptorUsize,
                OnceActionStdFunctionAdaptorUsize::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_usize_impl(this: *mut Self, __f: *mut ReturnActionImpl<i32, usize>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ReturnActionImpl<i32, usize>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_usize_impl);
        (*this).__policy = __policy::__create::<ReturnActionImpl<i32, usize>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ReturnActionImpl<i32, usize>,
                ReturnActionImpl::<i32, usize>::new_move(*__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ReturnActionImpl<i32, usize>>()) as *mut ReturnActionImpl<i32, usize>,
                ReturnActionImpl::<i32, usize>::new_move(*__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor(
        this: *mut Self,
        __f: *mut TypedExpectationActionAdaptor<function_2<usize>>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TypedExpectationActionAdaptor<function_2<usize>>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_action_adaptor);
        (*this).__policy = __policy::__create::<TypedExpectationActionAdaptor<function_2<usize>>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TypedExpectationActionAdaptor<function_2<usize>>,
                TypedExpectationActionAdaptor::<function_2<usize>>::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TypedExpectationActionAdaptor<function_2<usize>>>())
                    as *mut TypedExpectationActionAdaptor<function_2<usize>>,
                TypedExpectationActionAdaptor::<function_2<usize>>::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }
}

impl __policy_func_59 {
    #[inline]
    pub unsafe fn __call_func_u16(__buf: *const __policy_storage, __args: u16, __args_3: u16) -> u16 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut plus<u16>;
        __invoke_r_ref_2::<plus<u16>, u16, u16, u16, plus<u16>, u16, u16>(*func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn construct_from_u16(this: *mut Self, __f: plus<u16>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<plus<u16>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_u16);
        (*this).__policy = __policy::__create::<plus<u16>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut plus<u16>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<plus<u16>>());
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_64 {
    #[inline]
    pub unsafe fn __call_func_indexed_iterable_to_list_callback_closure(
        __buf: *const __policy_storage,
    ) -> MaybeLocal<Value> {
        let func = *(*__buf).__large() as *mut IndexedIterableToListCallbackClosure;
        __invoke_r::<*mut IndexedIterableToListCallbackClosure, MaybeLocal<Value>, IndexedIterableToListCallbackClosure>(
            func,
        )
    }

    #[inline]
    pub unsafe fn construct_from_indexed_iterable_to_list_callback_closure(
        this: *mut Self,
        __f: *mut IndexedIterableToListCallbackClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const IndexedIterableToListCallbackClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_indexed_iterable_to_list_callback_closure);
        (*this).__policy = __policy::__create::<IndexedIterableToListCallbackClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut IndexedIterableToListCallbackClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<IndexedIterableToListCallbackClosure>())
                    as *mut IndexedIterableToListCallbackClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func_75 {
    #[inline]
    pub unsafe fn __call_func_logical_or_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut LogicalOrClosure;
        __invoke_r::<*mut LogicalOrClosure, TNode<BoolT>, LogicalOrClosure>(func)
    }

    #[inline]
    pub unsafe fn __call_func_logical_and_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut LogicalAndClosure;
        __invoke_r::<*mut LogicalAndClosure, TNode<BoolT>, LogicalAndClosure>(func)
    }

    #[inline]
    pub unsafe fn __call_func_logical_any_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut LogicalAnyClosure;
        __invoke_r::<*mut LogicalAnyClosure, TNode<BoolT>, LogicalAnyClosure>(func)
    }

    #[inline]
    pub unsafe fn __call_func_logical_any_closure_2(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = *(*__buf).__large() as *mut LogicalAnyClosureBoolT;
        __invoke_r::<*mut LogicalAnyClosureBoolT, TNode<BoolT>, LogicalAnyClosureBoolT>(func)
    }

    #[inline]
    pub unsafe fn __call_func_logical_any_closure_3(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = *(*__buf).__large() as *mut LogicalAnyClosureTestBodyClosure;
        __invoke_r::<*mut LogicalAnyClosureTestBodyClosure, TNode<BoolT>, LogicalAnyClosureTestBodyClosure>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure;
        __invoke_r::<
            *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure,
            TNode<BoolT>,
            CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_2(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2;
        __invoke_r::<
            *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2,
            TNode<BoolT>,
            CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_3(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3;
        __invoke_r::<
            *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3,
            TNode<BoolT>,
            CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3,
        >(func)
    }

    #[inline]
    pub unsafe fn construct_from_logical_or_closure(this: *mut Self, __f: *mut LogicalOrClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LogicalOrClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_logical_or_closure);
        (*this).__policy = __policy::__create::<LogicalOrClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut LogicalOrClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<LogicalOrClosure>()) as *mut LogicalOrClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_logical_and_closure(this: *mut Self, __f: *mut LogicalAndClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LogicalAndClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_logical_and_closure);
        (*this).__policy = __policy::__create::<LogicalAndClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut LogicalAndClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<LogicalAndClosure>()) as *mut LogicalAndClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_logical_any_closure_2(this: *mut Self, __f: *mut LogicalAnyClosureBoolT) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LogicalAnyClosureBoolT>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_logical_any_closure_2);
        (*this).__policy = __policy::__create::<LogicalAnyClosureBoolT>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut LogicalAnyClosureBoolT, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<LogicalAnyClosureBoolT>()) as *mut LogicalAnyClosureBoolT, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_logical_any_closure(this: *mut Self, __f: *mut LogicalAnyClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LogicalAnyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_logical_any_closure);
        (*this).__policy = __policy::__create::<LogicalAnyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut LogicalAnyClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<LogicalAnyClosure>()) as *mut LogicalAnyClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_logical_any_closure_3(this: *mut Self, __f: *mut LogicalAnyClosureTestBodyClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LogicalAnyClosureTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_logical_any_closure_3);
        (*this).__policy = __policy::__create::<LogicalAnyClosureTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut LogicalAnyClosureTestBodyClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<LogicalAnyClosureTestBodyClosure>())
                    as *mut LogicalAnyClosureTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure>())
                    as *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2>())
                    as *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_3(
        this: *mut Self,
        __f: *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_3);
        (*this).__policy = __policy::__create::<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3>())
                    as *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func_110 {
    #[inline]
    pub unsafe fn __call_func_code_assembler_tester_closure_zone_3(
        __buf: *const __policy_storage,
        __args: *mut Zone,
    ) -> *mut CallDescriptor {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeAssemblerTesterClosure;
        __invoke_r_3::<
            *mut CodeAssemblerTesterClosure,
            *mut Zone,
            *mut CallDescriptor,
            CodeAssemblerTesterClosure,
            *mut Zone,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn construct_from_code_assembler_tester_closure_3(
        this: *mut Self,
        __f: *mut CodeAssemblerTesterClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CodeAssemblerTesterClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_code_assembler_tester_closure_zone_3);
        (*this).__policy = __policy::__create::<CodeAssemblerTesterClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeAssemblerTesterClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeAssemblerTesterClosure>()) as *mut CodeAssemblerTesterClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func_113 {
    pub unsafe fn __call_func_plain_compile_run_with_node_observer_closure(
        p0: *const __policy_storage,
        p1: *const Node,
        p2: *const ObservableNodeState,
    ) -> i32 {
        Self::__call_func_5::<
            *const Node,
            *const ObservableNodeState,
            NodeObserverObservation,
            CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure_2,
        >(p0, p1, p2) as i32
    }

    pub unsafe fn __call_func_plain_operator_change_closure(
        p0: *const __policy_storage,
        p1: *const Node,
        p2: *const ObservableNodeState,
    ) -> i32 {
        Self::__call_func_5::<
            *const Node,
            *const ObservableNodeState,
            NodeObserverObservation,
            TestSloppyEqualityFactoryOperatorChangeClosure_2,
        >(p0, p1, p2) as i32
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_node(
        __buf: *const __policy_storage,
        __args: *const Node,
        __args_3: *const ObservableNodeState,
    ) -> NodeObserverObservation {
        let func = *(*__buf).__large() as *mut VerifyTypeTestTestVerifyTypeTestTestBodyClosure;
        __invoke_r_ref_2::<
            *mut VerifyTypeTestTestVerifyTypeTestTestBodyClosure,
            *const Node,
            *const ObservableNodeState,
            NodeObserverObservation,
            VerifyTypeTestTestVerifyTypeTestTestBodyClosure,
            *const Node,
            *const ObservableNodeState,
        >(func, __args, __args_3)
    }

    pub unsafe fn __call_func_plain_test_body_closure_node(
        p0: *const __policy_storage,
        p1: *const Node,
        p2: *const ObservableNodeState,
    ) -> i32 {
        Self::__call_func_test_body_closure_node(p0, p1, p2) as i32
    }

    #[inline]
    pub unsafe fn construct_from_compile_run_with_node_observer_closure(
        this: *mut Self,
        __f: *mut CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_compile_run_with_node_observer_closure);
        (*this).__policy = __policy::__create::<CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure_2>())
                    as *mut CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_operator_change_closure(
        this: *mut Self,
        __f: *mut TestSloppyEqualityFactoryOperatorChangeClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestSloppyEqualityFactoryOperatorChangeClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_operator_change_closure);
        (*this).__policy = __policy::__create::<TestSloppyEqualityFactoryOperatorChangeClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut TestSloppyEqualityFactoryOperatorChangeClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TestSloppyEqualityFactoryOperatorChangeClosure_2>())
                    as *mut TestSloppyEqualityFactoryOperatorChangeClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut VerifyTypeTestTestVerifyTypeTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const VerifyTypeTestTestVerifyTypeTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_node);
        (*this).__policy = __policy::__create::<VerifyTypeTestTestVerifyTypeTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut VerifyTypeTestTestVerifyTypeTestTestBodyClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<VerifyTypeTestTestVerifyTypeTestTestBodyClosure>())
                    as *mut VerifyTypeTestTestVerifyTypeTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func_115 {
    pub unsafe fn __call_func_plain_test_unary_monotonicity_closure(
        p0: *const __policy_storage,
        p1: *mut Type,
    ) -> Type {
        Self::__call_func::<Type, TestUnaryMonotonicityClosure, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_6(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_15, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_5(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_4, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_7(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_27, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_26(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_18(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_28, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_30(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_11, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_9(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_5, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_15(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_13, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_23(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_2, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_25(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_9, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_24(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_8, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_34, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_12(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_16, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_33(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_33, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_35(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_31, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_34(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_7, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_27(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_30, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_14(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_19, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_28(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_18, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_3(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_35, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_2(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_3, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_11(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_17, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_8(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_14, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_22(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_24, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_32(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_26, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_19(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_12, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_13(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_10, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_20(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_6, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_10(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_32, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_31(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_23, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_21(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_25, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_29(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_20, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_17(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_29, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_16(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_22, Type, (), 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_4(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_21, Type, (), 0>(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_test_unary_monotonicity_closure(
        this: *mut Self,
        __f: *mut TestUnaryMonotonicityClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestUnaryMonotonicityClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_unary_monotonicity_closure);
        (*this).__policy = __policy::__create::<TestUnaryMonotonicityClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut TestUnaryMonotonicityClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TestUnaryMonotonicityClosure>()) as *mut TestUnaryMonotonicityClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_14(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_26);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_2(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_23);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_2>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_31(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_2);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_3>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_3>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_5);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_4>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_4>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_19(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_5,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_5>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_9);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_5>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_5,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_5>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_5,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_23(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_6,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_6>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_20);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_6>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_6,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_6>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_6,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_16(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_7,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_7>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_34);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_7>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_7,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_7>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_7,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_30(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_8,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_8>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_24);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_8>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_8,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_8>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_8,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_28(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_9,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_9>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_25);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_9>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_9,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_9>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_9,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_35(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_10,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_10>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_13);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_10>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_10,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_10>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_10,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_15(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_11,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_11>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_30);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_11>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_11,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_11>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_11,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_6(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_12,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_12>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_19);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_12>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_12,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_12>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_12,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_32(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_13,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_13>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_15);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_13>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_13,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_13>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_13,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_24(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_14,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_14>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_8);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_14>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_14,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_14>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_14,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_4(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_15,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_15>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_6);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_15>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_15,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_15>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_15,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_27(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_16,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_16>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_12);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_16>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_16,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_16>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_16,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_3(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_17,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_17>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_11);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_17>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_17,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_17>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_17,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_18(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_18,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_18>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_28);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_18>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_18,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_18>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_18,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_26(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_19,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_19>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_14);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_19>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_19,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_19>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_19,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_9(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_20,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_20>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_29);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_20>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_20,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_20>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_20,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_25(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_21,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_21>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_4);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_21>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_21,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_21>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_21,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_17(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_22,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_22>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_16);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_22>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_22,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_22>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_22,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_10(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_23,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_23>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_31);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_23>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_23,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_23>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_23,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_8(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_24,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_24>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_22);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_24>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_24,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_24>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_24,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_22(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_25,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_25>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_21);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_25>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_25,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_25>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_25,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_29(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_26,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_26>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_32);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_26>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_26,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_26>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_26,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_5(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_27,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_27>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_7);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_27>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_27,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_27>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_27,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_13(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_28,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_28>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_18);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_28>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_28,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_28>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_28,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_12(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_29,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_29>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_17);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_29>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_29,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_29>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_29,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_34(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_30,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_30>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_27);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_30>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_30,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_30>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_30,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_7(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_31,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_31>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_35);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_31>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_31,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_31>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_31,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_20(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_32,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_32>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_10);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_32>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_32,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_32>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_32,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_21(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_33,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_33>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_33);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_33>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_33,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_33>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_33,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_11(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_34,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_34>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_34>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_34,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_34>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_34,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_33(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_35,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_35>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_3);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_35>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_35,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_35>())
                    as *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_35,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_116 {
    pub unsafe fn __call_func_plain_test_binary_monotonicity_closure(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<Type, Type, Type, TestBinaryMonotonicityClosure>(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_7(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_3,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_2(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_10,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_15(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_11,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_12(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_15,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_10(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_5,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_6(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_13,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_9(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_8,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_11(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_9,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_4(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_6,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_14,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_13(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_16,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_5(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_2,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_16(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_12,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_14(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<Type, Type, Type, TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure>(
            p0, *p1, *p2,
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_3(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_7,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_8(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_4,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_25(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_10,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_29(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_4,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_27(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_11,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_30(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_6,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_24(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_3,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_20(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_7,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_31(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_16,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_19(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_5,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_22(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_12,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_23(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_13,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_26(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_14,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_18(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_8,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_32(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_2,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_28(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_15,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_21(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_17(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<
            Type,
            Type,
            Type,
            TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_9,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_33(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<Type, Type, Type, TyperTestManualOperationNumberMaxTestTestBodyClosure>(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_34(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_5::<Type, Type, Type, TyperTestManualOperationNumberMinTestTestBodyClosure>(p0, *p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_test_binary_monotonicity_closure(
        this: *mut Self,
        __f: *mut TestBinaryMonotonicityClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestBinaryMonotonicityClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_binary_monotonicity_closure);
        (*this).__policy = __policy::__create::<TestBinaryMonotonicityClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut TestBinaryMonotonicityClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TestBinaryMonotonicityClosure>()) as *mut TestBinaryMonotonicityClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_16(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_14);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure>())
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_13(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_5);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_2>())
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_14(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_7);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_3>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_3>())
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_10(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_8);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_4>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_4>())
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_5(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_5,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_5>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_10);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_5>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_5,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_5>())
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_5,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_7(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_6,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_6>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_4);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_6>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_6,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_6>())
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_6,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_3(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_7,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_7>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_3);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_7>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_7,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_7>())
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_7,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_2(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_8,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_8>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_9);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_8>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_8,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_8>())
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_8,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_6(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_9,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_9>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_11);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_9>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_9,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_9>())
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_9,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_8(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_10,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_10>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_2);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_10>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_10,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_10>(),
                ) as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_10,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_12(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_11,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_11>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_15);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_11>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_11,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_11>(),
                ) as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_11,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_11(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_12,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_12>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_16);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_12>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_12,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_12>(),
                ) as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_12,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_4(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_13,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_13>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_6);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_13>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_13,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_13>(),
                ) as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_13,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_15(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_14,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_14>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_14>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_14,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_14>(),
                ) as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_14,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_9(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_15,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_15>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_12);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_15>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_15,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_15>(),
                ) as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_15,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_16,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_16>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_13);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_16>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_16,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_16>(),
                ) as *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_16,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_25(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_21);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure>(),
                ) as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_26(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_32);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_2>(),
                ) as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_22(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_24);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_3>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_3>(),
                ) as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_27(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_29);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_4>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_4>(),
                ) as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_30(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_5,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_5>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_19);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_5>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_5,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_5>(),
                ) as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_5,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_23(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_6,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_6>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_30);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_6>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_6,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_6>(),
                ) as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_6,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_18(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_7,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_7>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_20);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_7>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_7,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_7>(),
                ) as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_7,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_29(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_8,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_8>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_18);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_8>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_8,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_8>(),
                ) as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_8,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_17(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_9,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_9>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_17);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_9>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_9,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_9>(),
                ) as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_9,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_28(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_10,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_10>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_25);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_10>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_10,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_10,
                >())
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_10,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_24(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_11,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_11>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_27);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_11>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_11,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_11,
                >())
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_11,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_19(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_12,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_12>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_22);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_12>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_12,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_12,
                >())
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_12,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_21(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_13,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_13>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_23);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_13>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_13,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_13,
                >())
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_13,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_20(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_14,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_14>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_26);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_14>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_14,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_14,
                >())
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_14,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_32(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_15,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_15>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_28);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_15>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_15,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_15,
                >())
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_15,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_31(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_16,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_16>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_31);
        (*this).__policy =
            __policy::__create::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_16>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_16,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_16,
                >())
                    as *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_16,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_33(
        this: *mut Self,
        __f: *mut TyperTestManualOperationNumberMaxTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestManualOperationNumberMaxTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_33);
        (*this).__policy = __policy::__create::<TyperTestManualOperationNumberMaxTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestManualOperationNumberMaxTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestManualOperationNumberMaxTestTestBodyClosure>())
                    as *mut TyperTestManualOperationNumberMaxTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_34(
        this: *mut Self,
        __f: *mut TyperTestManualOperationNumberMinTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestManualOperationNumberMinTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_34);
        (*this).__policy = __policy::__create::<TyperTestManualOperationNumberMinTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TyperTestManualOperationNumberMinTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TyperTestManualOperationNumberMinTestTestBodyClosure>())
                    as *mut TyperTestManualOperationNumberMinTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_118 {
    #[inline]
    pub unsafe fn __call_func_reduce_new_array_closure(__buf: *const __policy_storage) -> V<WordWithBits<32>> {
        let func = *(*__buf).__large()
            as *mut MachineLoweringReducerReduceNewArrayClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >;
        __invoke_r::<
            *mut MachineLoweringReducerReduceNewArrayClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
            V<WordWithBits<32>>,
            MachineLoweringReducerReduceNewArrayClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_double_array_min_max_closure(
        __buf: *const __policy_storage,
    ) -> V<WordWithBits<32>> {
        let func = *(*__buf).__large()
            as *mut MachineLoweringReducerReduceDoubleArrayMinMaxClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >;
        __invoke_r::<
            *mut MachineLoweringReducerReduceDoubleArrayMinMaxClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
            V<WordWithBits<32>>,
            MachineLoweringReducerReduceDoubleArrayMinMaxClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_create_substring_closure(__buf: *const __policy_storage) -> V<WordWithBits<32>> {
        let func = *(*__buf).__large()
            as *mut MachineLoweringReducerCreateSubstringClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >;
        __invoke_r::<
            *mut MachineLoweringReducerCreateSubstringClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
            V<WordWithBits<32>>,
            MachineLoweringReducerCreateSubstringClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_create_substring_closure_3(__buf: *const __policy_storage) -> V<WordWithBits<32>> {
        let func = *(*__buf).__large()
            as *mut MachineLoweringReducerCreateSubstringClosure_2<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >;
        __invoke_r::<
            *mut MachineLoweringReducerCreateSubstringClosure_2<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
            V<WordWithBits<32>>,
            MachineLoweringReducerCreateSubstringClosure_2<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_locale_compare_intl_closure(
        __buf: *const __policy_storage,
    ) -> V<WordWithBits<32>> {
        let func = *(*__buf).__large()
            as *mut MachineLoweringReducerReduceStringLocaleCompareIntlClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >;
        __invoke_r::<
            *mut MachineLoweringReducerReduceStringLocaleCompareIntlClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
            V<WordWithBits<32>>,
            MachineLoweringReducerReduceStringLocaleCompareIntlClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure(__buf: *const __policy_storage) -> V<WordWithBits<32>> {
        let func = *(*__buf).__large()
            as *mut LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance;
        __invoke_r::<
            *mut LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance,
            V<WordWithBits<32>>,
            LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_2(__buf: *const __policy_storage) -> V<WordWithBits<32>> {
        let func = *(*__buf).__large()
            as *mut LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance;
        __invoke_r::<
            *mut LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance,
            V<WordWithBits<32>>,
            LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_3(__buf: *const __policy_storage) -> V<WordWithBits<32>> {
        let func = *(*__buf).__large()
            as *mut LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance;
        __invoke_r::<
            *mut LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance,
            V<WordWithBits<32>>,
            LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_4(__buf: *const __policy_storage) -> V<WordWithBits<32>> {
        let func = *(*__buf).__large()
            as *mut LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance;
        __invoke_r::<
            *mut LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance,
            V<WordWithBits<32>>,
            LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance,
        >(func)
    }

    #[inline]
    pub unsafe fn construct_from_reduce_new_array_closure(
        this: *mut Self,
        __f: *mut MachineLoweringReducerReduceNewArrayClosure<
            EmitProjectionReducerMachineLoweringReducer,
            AssemblerMachineLoweringReducer,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const MachineLoweringReducerReduceNewArrayClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_new_array_closure);
        (*this).__policy = __policy::__create::<
            MachineLoweringReducerReduceNewArrayClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut MachineLoweringReducerReduceNewArrayClosure<
                        EmitProjectionReducerMachineLoweringReducer,
                        AssemblerMachineLoweringReducer,
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    MachineLoweringReducerReduceNewArrayClosure<
                        EmitProjectionReducerMachineLoweringReducer,
                        AssemblerMachineLoweringReducer,
                    >,
                >())
                    as *mut MachineLoweringReducerReduceNewArrayClosure<
                        EmitProjectionReducerMachineLoweringReducer,
                        AssemblerMachineLoweringReducer,
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_double_array_min_max_closure(
        this: *mut Self,
        __f: *mut MachineLoweringReducerReduceDoubleArrayMinMaxClosure<
            EmitProjectionReducerMachineLoweringReducer,
            AssemblerMachineLoweringReducer,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const MachineLoweringReducerReduceDoubleArrayMinMaxClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_double_array_min_max_closure);
        (*this).__policy = __policy::__create::<
            MachineLoweringReducerReduceDoubleArrayMinMaxClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut MachineLoweringReducerReduceDoubleArrayMinMaxClosure<
                        EmitProjectionReducerMachineLoweringReducer,
                        AssemblerMachineLoweringReducer,
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    MachineLoweringReducerReduceDoubleArrayMinMaxClosure<
                        EmitProjectionReducerMachineLoweringReducer,
                        AssemblerMachineLoweringReducer,
                    >,
                >())
                    as *mut MachineLoweringReducerReduceDoubleArrayMinMaxClosure<
                        EmitProjectionReducerMachineLoweringReducer,
                        AssemblerMachineLoweringReducer,
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_create_substring_closure(
        this: *mut Self,
        __f: *mut MachineLoweringReducerCreateSubstringClosure<
            EmitProjectionReducerMachineLoweringReducer,
            AssemblerMachineLoweringReducer,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const MachineLoweringReducerCreateSubstringClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_create_substring_closure);
        (*this).__policy = __policy::__create::<
            MachineLoweringReducerCreateSubstringClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut MachineLoweringReducerCreateSubstringClosure<
                        EmitProjectionReducerMachineLoweringReducer,
                        AssemblerMachineLoweringReducer,
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    MachineLoweringReducerCreateSubstringClosure<
                        EmitProjectionReducerMachineLoweringReducer,
                        AssemblerMachineLoweringReducer,
                    >,
                >())
                    as *mut MachineLoweringReducerCreateSubstringClosure<
                        EmitProjectionReducerMachineLoweringReducer,
                        AssemblerMachineLoweringReducer,
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_create_substring_closure_3(
        this: *mut Self,
        __f: *mut MachineLoweringReducerCreateSubstringClosure_2<
            EmitProjectionReducerMachineLoweringReducer,
            AssemblerMachineLoweringReducer,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const MachineLoweringReducerCreateSubstringClosure_2<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_create_substring_closure_3);
        (*this).__policy = __policy::__create::<
            MachineLoweringReducerCreateSubstringClosure_2<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut MachineLoweringReducerCreateSubstringClosure_2<
                        EmitProjectionReducerMachineLoweringReducer,
                        AssemblerMachineLoweringReducer,
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    MachineLoweringReducerCreateSubstringClosure_2<
                        EmitProjectionReducerMachineLoweringReducer,
                        AssemblerMachineLoweringReducer,
                    >,
                >())
                    as *mut MachineLoweringReducerCreateSubstringClosure_2<
                        EmitProjectionReducerMachineLoweringReducer,
                        AssemblerMachineLoweringReducer,
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_locale_compare_intl_closure(
        this: *mut Self,
        __f: *mut MachineLoweringReducerReduceStringLocaleCompareIntlClosure<
            EmitProjectionReducerMachineLoweringReducer,
            AssemblerMachineLoweringReducer,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const MachineLoweringReducerReduceStringLocaleCompareIntlClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_locale_compare_intl_closure);
        (*this).__policy = __policy::__create::<
            MachineLoweringReducerReduceStringLocaleCompareIntlClosure<
                EmitProjectionReducerMachineLoweringReducer,
                AssemblerMachineLoweringReducer,
            >,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut MachineLoweringReducerReduceStringLocaleCompareIntlClosure<
                        EmitProjectionReducerMachineLoweringReducer,
                        AssemblerMachineLoweringReducer,
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    MachineLoweringReducerReduceStringLocaleCompareIntlClosure<
                        EmitProjectionReducerMachineLoweringReducer,
                        AssemblerMachineLoweringReducer,
                    >,
                >())
                    as *mut MachineLoweringReducerReduceStringLocaleCompareIntlClosure<
                        EmitProjectionReducerMachineLoweringReducer,
                        AssemblerMachineLoweringReducer,
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance>(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure);
        (*this).__policy =
            __policy::__create::<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance,
                >())
                    as *mut LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_2(
        this: *mut Self,
        __f: *mut LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance>(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_2);
        (*this).__policy =
            __policy::__create::<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance,
                >())
                    as *mut LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_3(
        this: *mut Self,
        __f: *mut LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_3);
        (*this).__policy =
            __policy::__create::<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance,
                >())
                    as *mut LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_4(
        this: *mut Self,
        __f: *mut LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_4);
        (*this).__policy = __policy::__create::<
            LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance,
                >())
                    as *mut LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage)> {
    #[inline]
    pub unsafe fn __call_func_test_body_closure(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure;
        __invoke_r_void::<
            *mut MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure,
            MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_2(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure;
        __invoke_r_void::<
            *mut MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure,
            MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_3(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure;
        __invoke_r_void::<
            *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure,
            MicrotaskQueueTestBufferGrowthTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_4(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2;
        __invoke_r_void::<
            *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2,
            MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_5(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3;
        __invoke_r_void::<
            *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3,
            MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_6(__buf: *const __policy_storage) {}

    #[inline]
    pub unsafe fn __call_func_test_body_closure_7(__buf: *const __policy_storage) {}

    #[inline]
    pub unsafe fn __call_func_test_body_closure_8(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure;
        __invoke_r_void::<
            *mut MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure,
            MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_9(__buf: *const __policy_storage) {}

    #[inline]
    pub unsafe fn __call_func_test_body_closure_10(__buf: *const __policy_storage) {
        let func =
            *(*__buf).__large() as *mut CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure;
        __invoke_r_void::<
            *mut CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure,
            CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_11(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure;
        __invoke_r_void::<
            *mut CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure,
            CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_12(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure;
        __invoke_r_void::<
            *mut GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure,
            GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_13(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2;
        __invoke_r_void::<
            *mut GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2,
            GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_14(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure;
        __invoke_r_void::<
            *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure,
            InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_15(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2;
        __invoke_r_void::<
            *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2,
            InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_16(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3;
        __invoke_r_void::<
            *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3,
            InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_17(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4;
        __invoke_r_void::<
            *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4,
            InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_set_time_and_wake_up_runner_closure(__buf: *const __policy_storage) {}

    #[inline]
    pub unsafe fn __call_func_test_body_closure_18(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure;
        __invoke_r_void::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure,
            DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_19(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2;
        __invoke_r_void::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2,
            DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_20(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3;
        __invoke_r_void::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3,
            DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_21(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure;
        __invoke_r_void::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure,
            DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_22(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2;
        __invoke_r_void::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2,
            DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_23(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3;
        __invoke_r_void::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3,
            DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_24(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure;
        __invoke_r_void::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure,
            DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_25(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2;
        __invoke_r_void::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2,
            DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_26(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3;
        __invoke_r_void::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3,
            DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_27(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure;
        __invoke_r_void::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure,
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_28(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2;
        __invoke_r_void::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2,
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_29(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3;
        __invoke_r_void::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3,
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_30(__buf: *const __policy_storage) {
        let func = *(*__buf).__large()
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure;
        __invoke_r_void::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure,
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_31(__buf: *const __policy_storage) {
        let func = *(*__buf).__large()
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2;
        __invoke_r_void::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2,
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_32(__buf: *const __policy_storage) {
        let func = *(*__buf).__large()
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3;
        __invoke_r_void::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3,
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_33(__buf: *const __policy_storage) {
        let func = *(*__buf).__large()
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4;
        __invoke_r_void::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4,
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_34(__buf: *const __policy_storage) {
        let func = *(*__buf).__large()
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5;
        __invoke_r_void::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5,
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_35(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_3;
        __invoke_r_void::<
            *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_3,
            SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_3,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_wasm_remove_break_point_closure(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmWasmRemoveBreakPointClosure;
        __invoke_r_void::<*mut RunWasmWasmRemoveBreakPointClosure, RunWasmWasmRemoveBreakPointClosure>(func);
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_wasm_remove_last_break_point_closure(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmWasmRemoveLastBreakPointClosure;
        __invoke_r_void::<*mut RunWasmWasmRemoveLastBreakPointClosure, RunWasmWasmRemoveLastBreakPointClosure>(func);
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_wasm_remove_all_break_point_closure(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut RunWasmWasmRemoveAllBreakPointClosure;
        __invoke_r_void::<*mut RunWasmWasmRemoveAllBreakPointClosure, RunWasmWasmRemoveAllBreakPointClosure>(func);
    }

    #[inline]
    pub unsafe fn __call_func_break_point_closure(__buf: *const __policy_storage) {}

    #[inline]
    pub unsafe fn __call_func_test_body_closure_36(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GTestTestAdaptorTestBodyClosure;
        __invoke_r_void::<*mut GTestTestAdaptorTestBodyClosure, GTestTestAdaptorTestBodyClosure>(func);
    }

    #[inline]
    pub unsafe fn __call_func_configuration_closure(__buf: *const __policy_storage) {}

    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor(__buf: *const __policy_storage) {
        let func = *(*__buf).__large()
            as *mut OnceActionStdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>;
        __invoke_r_void::<
            OnceActionStdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>,
            OnceActionStdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>,
        >(*func);
    }

    #[inline]
    pub unsafe fn __call_func_action_adaptor(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut TypedExpectationActionAdaptor<function_6>;
        __invoke_r_void::<TypedExpectationActionAdaptor<function_6>, TypedExpectationActionAdaptor<function_6>>(*func);
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure);
        (*this).__policy = __policy::__create::<MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure>())
                    as *mut MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_2(
        this: *mut Self,
        __f: *mut MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_2);
        (*this).__policy = __policy::__create::<MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure>())
                    as *mut MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_3(
        this: *mut Self,
        __f: *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const MicrotaskQueueTestBufferGrowthTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_3);
        (*this).__policy = __policy::__create::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure>())
                    as *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_4(
        this: *mut Self,
        __f: *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_4);
        (*this).__policy = __policy::__create::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2>())
                    as *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_5(
        this: *mut Self,
        __f: *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_5);
        (*this).__policy = __policy::__create::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3>())
                    as *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_6(
        this: *mut Self,
        __f: *mut MicrotaskQueueTestVisitRootTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const MicrotaskQueueTestVisitRootTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_6);
        (*this).__policy = __policy::__create::<MicrotaskQueueTestVisitRootTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut MicrotaskQueueTestVisitRootTestTestBodyClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<MicrotaskQueueTestVisitRootTestTestBodyClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_7(
        this: *mut Self,
        __f: *mut MicrotaskQueueTestVisitRootTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const MicrotaskQueueTestVisitRootTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_7);
        (*this).__policy = __policy::__create::<MicrotaskQueueTestVisitRootTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut MicrotaskQueueTestVisitRootTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<MicrotaskQueueTestVisitRootTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_8(
        this: *mut Self,
        __f: *mut MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_8);
        (*this).__policy = __policy::__create::<MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure>())
                    as *mut MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_9(
        this: *mut Self,
        __f: *mut CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_9);
        (*this).__policy =
            __policy::__create::<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure::construct_move(
                &raw mut (*this).__buf.__small
                    as *mut CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure,
                __f,
            );
        } else {
            let p = rt::operator_new(size_of::<
                CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure,
            >())
                as *mut CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure;
            CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure::construct_move(p, __f);
            *(*this).__buf.__large() = p as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_10(
        this: *mut Self,
        __f: *mut CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_10);
        (*this).__policy =
            __policy::__create::<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure::construct_move(
                &raw mut (*this).__buf.__small
                    as *mut CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure,
                __f,
            );
        } else {
            let p = rt::operator_new(
                size_of::<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>(),
            ) as *mut CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure;
            CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure::construct_move(p, __f);
            *(*this).__buf.__large() = p as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_11(
        this: *mut Self,
        __f: *mut CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_11);
        (*this).__policy = __policy::__create::<CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure>())
                    as *mut CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_12(
        this: *mut Self,
        __f: *mut GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_12);
        (*this).__policy = __policy::__create::<GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure>())
                    as *mut GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_13(
        this: *mut Self,
        __f: *mut GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_13);
        (*this).__policy = __policy::__create::<GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2>())
                    as *mut GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_14(
        this: *mut Self,
        __f: *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_14);
        (*this).__policy = __policy::__create::<
            InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure,
                >())
                    as *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_15(
        this: *mut Self,
        __f: *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_15);
        (*this).__policy = __policy::__create::<
            InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2,
                >())
                    as *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_16(
        this: *mut Self,
        __f: *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_16);
        (*this).__policy = __policy::__create::<
            InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3,
                >())
                    as *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_17(
        this: *mut Self,
        __f: *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_17);
        (*this).__policy = __policy::__create::<
            InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4,
                >())
                    as *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_set_time_and_wake_up_runner_closure(
        this: *mut Self,
        __f: *mut SetTimeAndWakeUpRunnerClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SetTimeAndWakeUpRunnerClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_set_time_and_wake_up_runner_closure);
        (*this).__policy = __policy::__create::<SetTimeAndWakeUpRunnerClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SetTimeAndWakeUpRunnerClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<SetTimeAndWakeUpRunnerClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_18(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_18);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure>(),
                ) as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_19(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_19);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2,
                >())
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_20(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_20);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3,
                >())
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_21(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_21);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure,
                >())
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_22(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_22);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2,
                >())
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_23(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_23);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3,
                >())
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_24(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_24);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure>(),
                ) as *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_25(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_25);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2>(),
                ) as *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_26(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_26);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3>(),
                ) as *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_27(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_27);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure>())
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_28(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_28);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2>())
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_29(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_29);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3>())
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_30(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_30);
        (*this).__policy = __policy::__create::<
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure,
                >())
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_31(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_31);
        (*this).__policy = __policy::__create::<
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2,
                >())
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_32(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_32);
        (*this).__policy = __policy::__create::<
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3,
                >())
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_33(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_33);
        (*this).__policy = __policy::__create::<
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4,
                >())
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_34(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_34);
        (*this).__policy = __policy::__create::<
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5,
                >())
                    as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_35(
        this: *mut Self,
        __f: *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_35);
        (*this).__policy = __policy::__create::<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_3>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_3>())
                    as *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_wasm_remove_break_point_closure(
        this: *mut Self,
        __f: *mut RunWasmWasmRemoveBreakPointClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmWasmRemoveBreakPointClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_wasm_remove_break_point_closure);
        (*this).__policy = __policy::__create::<RunWasmWasmRemoveBreakPointClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RunWasmWasmRemoveBreakPointClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RunWasmWasmRemoveBreakPointClosure>())
                    as *mut RunWasmWasmRemoveBreakPointClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_wasm_remove_last_break_point_closure(
        this: *mut Self,
        __f: *mut RunWasmWasmRemoveLastBreakPointClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmWasmRemoveLastBreakPointClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_wasm_remove_last_break_point_closure);
        (*this).__policy = __policy::__create::<RunWasmWasmRemoveLastBreakPointClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RunWasmWasmRemoveLastBreakPointClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RunWasmWasmRemoveLastBreakPointClosure>())
                    as *mut RunWasmWasmRemoveLastBreakPointClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_wasm_wasm_remove_all_break_point_closure(
        this: *mut Self,
        __f: *mut RunWasmWasmRemoveAllBreakPointClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunWasmWasmRemoveAllBreakPointClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_wasm_wasm_remove_all_break_point_closure);
        (*this).__policy = __policy::__create::<RunWasmWasmRemoveAllBreakPointClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RunWasmWasmRemoveAllBreakPointClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RunWasmWasmRemoveAllBreakPointClosure>())
                    as *mut RunWasmWasmRemoveAllBreakPointClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_break_point_closure(this: *mut Self, __f: *mut BreakPointClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const BreakPointClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_break_point_closure);
        (*this).__policy = __policy::__create::<BreakPointClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut BreakPointClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<BreakPointClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_36(this: *mut Self, __f: *mut GTestTestAdaptorTestBodyClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const GTestTestAdaptorTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_36);
        (*this).__policy = __policy::__create::<GTestTestAdaptorTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut GTestTestAdaptorTestBodyClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<GTestTestAdaptorTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_configuration_closure(this: *mut Self, __f: *mut ConfigurationClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ConfigurationClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_configuration_closure);
        (*this).__policy = __policy::__create::<ConfigurationClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ConfigurationClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ConfigurationClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor(
        this: *mut Self,
        __f: *mut OnceActionStdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const OnceActionStdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_std_function_adaptor);
        (*this).__policy = __policy::__create::<
            OnceActionStdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut OnceActionStdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>,
                OnceActionStdFunctionAdaptor::<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>::new_move(
                    __f,
                ),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    OnceActionStdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>,
                >())
                    as *mut OnceActionStdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>,
                OnceActionStdFunctionAdaptor::<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>::new_move(
                    __f,
                ),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor(this: *mut Self, __f: *mut TypedExpectationActionAdaptor<function_6>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TypedExpectationActionAdaptor<function_6>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_action_adaptor);
        (*this).__policy = __policy::__create::<TypedExpectationActionAdaptor<function_6>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TypedExpectationActionAdaptor<function_6>,
                TypedExpectationActionAdaptor::<function_6>::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TypedExpectationActionAdaptor<function_6>>())
                    as *mut TypedExpectationActionAdaptor<function_6>,
                TypedExpectationActionAdaptor::<function_6>::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn assign_move_fn(this: *mut Self, __f: *mut Self) -> *mut Self {
        Self::assign(this, std::ptr::null_mut::<rt::c_void>());
        (*this).__buf = (*__f).__buf;
        (*this).__func = (*__f).__func;
        (*this).__policy = (*__f).__policy;
        (*__f).__policy = __policy::__create_empty_2();
        (*__f).__func = None;
        this
    }
}

impl __policy_func_120 {
    #[inline]
    pub unsafe fn __call_func_build_entire_dfa_closure(
        __buf: *const __policy_storage,
        __args: *const i32,
        __args_3: bool,
    ) {
        let func = *(*__buf).__large() as *mut RegexpDFABuildEntireDFAClosure_2;
        __invoke_r_void_ref_2::<RegexpDFABuildEntireDFAClosure_2, *const i32, bool>(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn construct_from_build_entire_dfa_closure(this: *mut Self, __f: *mut RegexpDFABuildEntireDFAClosure_2) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RegexpDFABuildEntireDFAClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_entire_dfa_closure);
        (*this).__policy = __policy::__create::<RegexpDFABuildEntireDFAClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RegexpDFABuildEntireDFAClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RegexpDFABuildEntireDFAClosure_2>())
                    as *mut RegexpDFABuildEntireDFAClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_122 {
    #[inline]
    pub unsafe fn __call_func_run_stream_test_incremental_caching_closure(
        __buf: *const __policy_storage,
        __args: *const shared_ptr<NativeModule>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunStreamTestIncrementalCachingClosure;
        __invoke_r_void_3::<
            *mut RunStreamTestIncrementalCachingClosure,
            *const shared_ptr<NativeModule>,
            RunStreamTestIncrementalCachingClosure,
            *const shared_ptr<NativeModule>,
            (),
        >(func, __args);
    }

    pub unsafe fn __call_func_plain_run_stream_test_more_functions_can_be_serialized_callback_closure(
        p0: *const __policy_storage,
        p1: *const shared_ptr<NativeModule>,
    ) {
        Self::__call_func_native_module::<RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_run_stream_test_more_functions_can_be_serialized_callback_with_timeout_closure(
        p0: *const __policy_storage,
        p1: *const shared_ptr<NativeModule>,
    ) {
        Self::__call_func_native_module::<RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure>(p0, *p1)
    }

    #[inline]
    pub unsafe fn __call_func_run_stream_test_hard_caching_threshold_closure(
        __buf: *const __policy_storage,
        __args: *const shared_ptr<NativeModule>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunStreamTestHardCachingThresholdClosure;
        __invoke_r_void_3::<
            *mut RunStreamTestHardCachingThresholdClosure,
            *const shared_ptr<NativeModule>,
            RunStreamTestHardCachingThresholdClosure,
            *const shared_ptr<NativeModule>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_run_stream_regress_caching_timeout_stuck_after_hard_threshold_closure(
        __buf: *const __policy_storage,
        __args: *const shared_ptr<NativeModule>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut RunStreamRegressCachingTimeoutStuckAfterHardThresholdClosure;
        __invoke_r_void_3::<
            *mut RunStreamRegressCachingTimeoutStuckAfterHardThresholdClosure,
            *const shared_ptr<NativeModule>,
            RunStreamRegressCachingTimeoutStuckAfterHardThresholdClosure,
            *const shared_ptr<NativeModule>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_run_stream_test_incremental_caching_closure(
        this: *mut Self,
        __f: *mut RunStreamTestIncrementalCachingClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunStreamTestIncrementalCachingClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_stream_test_incremental_caching_closure);
        (*this).__policy = __policy::__create::<RunStreamTestIncrementalCachingClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RunStreamTestIncrementalCachingClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RunStreamTestIncrementalCachingClosure>())
                    as *mut RunStreamTestIncrementalCachingClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_stream_test_more_functions_can_be_serialized_callback_closure(
        this: *mut Self,
        __f: *mut RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure>(__f) {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_plain_run_stream_test_more_functions_can_be_serialized_callback_closure);
        (*this).__policy = __policy::__create::<RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure>())
                    as *mut RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_stream_test_more_functions_can_be_serialized_callback_with_timeout_closure(
        this: *mut Self,
        __f: *mut RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure>(__f) {
            return;
        }
        (*this).__func = Some(
            Self::__call_func_plain_run_stream_test_more_functions_can_be_serialized_callback_with_timeout_closure,
        );
        (*this).__policy = __policy::__create::<RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure>())
                    as *mut RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_stream_test_hard_caching_threshold_closure(
        this: *mut Self,
        __f: *mut RunStreamTestHardCachingThresholdClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunStreamTestHardCachingThresholdClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_stream_test_hard_caching_threshold_closure);
        (*this).__policy = __policy::__create::<RunStreamTestHardCachingThresholdClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RunStreamTestHardCachingThresholdClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RunStreamTestHardCachingThresholdClosure>())
                    as *mut RunStreamTestHardCachingThresholdClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_stream_regress_caching_timeout_stuck_after_hard_threshold_closure(
        this: *mut Self,
        __f: *mut RunStreamRegressCachingTimeoutStuckAfterHardThresholdClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunStreamRegressCachingTimeoutStuckAfterHardThresholdClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_stream_regress_caching_timeout_stuck_after_hard_threshold_closure);
        (*this).__policy = __policy::__create::<RunStreamRegressCachingTimeoutStuckAfterHardThresholdClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut RunStreamRegressCachingTimeoutStuckAfterHardThresholdClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RunStreamRegressCachingTimeoutStuckAfterHardThresholdClosure>())
                    as *mut RunStreamRegressCachingTimeoutStuckAfterHardThresholdClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func_123 {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_parse_info(
        __buf: *const __policy_storage,
        __args: *const ParseInfo,
        __args_3: *mut DeclarationScope,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ParsingTestLexicalLoopVariableTestTestBodyClosure;
        __invoke_r_void_ref_2::<
            ParsingTestLexicalLoopVariableTestTestBodyClosure,
            *const ParseInfo,
            *mut DeclarationScope,
        >(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_parse_info_2(
        __buf: *const __policy_storage,
        __args: *const ParseInfo,
        __args_3: *mut DeclarationScope,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ParsingTestLexicalLoopVariableTestTestBodyClosure_2;
        __invoke_r_void_ref_2::<
            ParsingTestLexicalLoopVariableTestTestBodyClosure_2,
            *const ParseInfo,
            *mut DeclarationScope,
        >(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_parse_info_3(
        __buf: *const __policy_storage,
        __args: *const ParseInfo,
        __args_3: *mut DeclarationScope,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ParsingTestLexicalLoopVariableTestTestBodyClosure_3;
        __invoke_r_void_ref_2::<
            ParsingTestLexicalLoopVariableTestTestBodyClosure_3,
            *const ParseInfo,
            *mut DeclarationScope,
        >(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_parse_info_4(
        __buf: *const __policy_storage,
        __args: *const ParseInfo,
        __args_3: *mut DeclarationScope,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ParsingTestLexicalLoopVariableTestTestBodyClosure_4;
        __invoke_r_void_ref_2::<
            ParsingTestLexicalLoopVariableTestTestBodyClosure_4,
            *const ParseInfo,
            *mut DeclarationScope,
        >(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut ParsingTestLexicalLoopVariableTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ParsingTestLexicalLoopVariableTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_parse_info);
        (*this).__policy = __policy::__create::<ParsingTestLexicalLoopVariableTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ParsingTestLexicalLoopVariableTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ParsingTestLexicalLoopVariableTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_2(
        this: *mut Self,
        __f: *mut ParsingTestLexicalLoopVariableTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ParsingTestLexicalLoopVariableTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_parse_info_2);
        (*this).__policy = __policy::__create::<ParsingTestLexicalLoopVariableTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ParsingTestLexicalLoopVariableTestTestBodyClosure_2;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<ParsingTestLexicalLoopVariableTestTestBodyClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_3(
        this: *mut Self,
        __f: *mut ParsingTestLexicalLoopVariableTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ParsingTestLexicalLoopVariableTestTestBodyClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_parse_info_3);
        (*this).__policy = __policy::__create::<ParsingTestLexicalLoopVariableTestTestBodyClosure_3>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ParsingTestLexicalLoopVariableTestTestBodyClosure_3;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<ParsingTestLexicalLoopVariableTestTestBodyClosure_3>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_4(
        this: *mut Self,
        __f: *mut ParsingTestLexicalLoopVariableTestTestBodyClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ParsingTestLexicalLoopVariableTestTestBodyClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_parse_info_4);
        (*this).__policy = __policy::__create::<ParsingTestLexicalLoopVariableTestTestBodyClosure_4>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ParsingTestLexicalLoopVariableTestTestBodyClosure_4;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<ParsingTestLexicalLoopVariableTestTestBodyClosure_4>());
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Node)> {
    #[inline]
    pub unsafe fn __call_func_compile_run_with_node_observer_closure(
        __buf: *const __policy_storage,
        __args: *const Node,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure;
        __invoke_r_void_3::<
            *mut CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure,
            *const Node,
            CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure,
            *const Node,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_speculative_number_equal_closure(__buf: *const __policy_storage, __args: *const Node) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SpeculativeNumberEqualClosure;
        __invoke_r_void_3::<
            *mut SpeculativeNumberEqualClosure,
            *const Node,
            SpeculativeNumberEqualClosure,
            *const Node,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_js_equal_closure(__buf: *const __policy_storage, __args: *const Node) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut JSEqualClosure;
        __invoke_r_void_3::<*mut JSEqualClosure, *const Node, JSEqualClosure, *const Node, ()>(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_operator_change_closure(__buf: *const __policy_storage, __args: *const Node) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestSloppyEqualityFactoryOperatorChangeClosure;
        __invoke_r_void_3::<
            *mut TestSloppyEqualityFactoryOperatorChangeClosure,
            *const Node,
            TestSloppyEqualityFactoryOperatorChangeClosure,
            *const Node,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_node(__buf: *const __policy_storage, __args: *const Node) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut VerifyTypeTestTestVerifyTypeTestTestBodyClosure_2;
        __invoke_r_void_3::<
            *mut VerifyTypeTestTestVerifyTypeTestTestBodyClosure_2,
            *const Node,
            VerifyTypeTestTestVerifyTypeTestTestBodyClosure_2,
            *const Node,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_compile_run_with_node_observer_closure(
        this: *mut Self,
        __f: *mut CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_compile_run_with_node_observer_closure);
        (*this).__policy = __policy::__create::<CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure>())
                    as *mut CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_speculative_number_equal_closure(
        this: *mut Self,
        __f: *mut SpeculativeNumberEqualClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SpeculativeNumberEqualClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_speculative_number_equal_closure);
        (*this).__policy = __policy::__create::<SpeculativeNumberEqualClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut SpeculativeNumberEqualClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SpeculativeNumberEqualClosure>()) as *mut SpeculativeNumberEqualClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_js_equal_closure(this: *mut Self, __f: *mut JSEqualClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const JSEqualClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_js_equal_closure);
        (*this).__policy = __policy::__create::<JSEqualClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut JSEqualClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<JSEqualClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_operator_change_closure(
        this: *mut Self,
        __f: *mut TestSloppyEqualityFactoryOperatorChangeClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestSloppyEqualityFactoryOperatorChangeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_operator_change_closure);
        (*this).__policy = __policy::__create::<TestSloppyEqualityFactoryOperatorChangeClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut TestSloppyEqualityFactoryOperatorChangeClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TestSloppyEqualityFactoryOperatorChangeClosure>())
                    as *mut TestSloppyEqualityFactoryOperatorChangeClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut VerifyTypeTestTestVerifyTypeTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const VerifyTypeTestTestVerifyTypeTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_node);
        (*this).__policy = __policy::__create::<VerifyTypeTestTestVerifyTypeTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut VerifyTypeTestTestVerifyTypeTestTestBodyClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<VerifyTypeTestTestVerifyTypeTestTestBodyClosure_2>());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Graph)> {
    #[inline]
    pub unsafe fn __call_func_ts_simd256_verify_scope_closure(__buf: *const __policy_storage, __args: *const Graph) {
        let func = *(*__buf).__large() as *mut TSSimd256VerifyScopeClosure;
        __invoke_r_void_3::<
            *mut TSSimd256VerifyScopeClosure,
            *const Graph,
            TSSimd256VerifyScopeClosure,
            *const Graph,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_ts_simd256_verify_scope_closure(
        this: *mut Self,
        __f: *mut TSSimd256VerifyScopeClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TSSimd256VerifyScopeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_ts_simd256_verify_scope_closure);
        (*this).__policy = __policy::__create::<TSSimd256VerifyScopeClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TSSimd256VerifyScopeClosure,
                TSSimd256VerifyScopeClosure::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TSSimd256VerifyScopeClosure>()) as *mut TSSimd256VerifyScopeClosure,
                TSSimd256VerifyScopeClosure::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_126 {
    #[inline]
    pub unsafe fn __call_func_test_module_sharing_between_isolates_closure(
        __buf: *const __policy_storage,
        __args: *mut shared_ptr<NativeModule>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestModuleSharingBetweenIsolatesClosure;
        __invoke_r_void_native_module::<TestModuleSharingBetweenIsolatesClosure, *mut shared_ptr<NativeModule>>(
            func, __args,
        );
    }

    #[inline]
    pub unsafe fn construct_from_test_module_sharing_between_isolates_closure(
        this: *mut Self,
        __f: *mut TestModuleSharingBetweenIsolatesClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestModuleSharingBetweenIsolatesClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_module_sharing_between_isolates_closure);
        (*this).__policy = __policy::__create::<TestModuleSharingBetweenIsolatesClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut TestModuleSharingBetweenIsolatesClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TestModuleSharingBetweenIsolatesClosure>())
                    as *mut TestModuleSharingBetweenIsolatesClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut VariantValue)> {
    pub unsafe fn __call_func_plain_test_body_closure_wasm_module_object(
        p0: *const __policy_storage,
        p1: *mut VariantValue,
    ) {
        Self::__call_func_move_2::<ApiWasmTestWasmModuleCompilationBasicTestTestBodyClosure>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_finish_module_compilation_closure(
        p0: *const __policy_storage,
        p1: *mut VariantValue,
    ) {
        Self::__call_func_move_2::<FinishModuleCompilationClosure>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_wasm_module_object_2(
        p0: *const __policy_storage,
        p1: *mut VariantValue,
    ) {
        Self::__call_func_move_2::<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_run_stream_finish_stream_in_api_interrupt_is_deferred_closure(
        p0: *const __policy_storage,
        p1: *mut VariantValue,
    ) {
        Self::__call_func_move_2::<RunStreamFinishStreamInApiInterruptIsDeferredClosure_3>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_run_stream_finish_stream_in_api_interrupt_is_deferred_closure_2(
        p0: *const __policy_storage,
        p1: *mut VariantValue,
    ) {
        Self::__call_func_move_2::<RunStreamFinishStreamInApiInterruptIsDeferredClosure_4>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_run_stream_test_destroy_during_deserialization_finish_closure(
        p0: *const __policy_storage,
        p1: *mut VariantValue,
    ) {
        Self::__call_func_move_2::<RunStreamTestDestroyDuringDeserializationFinishClosure_2>(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut ApiWasmTestWasmModuleCompilationBasicTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ApiWasmTestWasmModuleCompilationBasicTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_wasm_module_object);
        (*this).__policy = __policy::__create::<ApiWasmTestWasmModuleCompilationBasicTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ApiWasmTestWasmModuleCompilationBasicTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ApiWasmTestWasmModuleCompilationBasicTestTestBodyClosure>())
                    as *mut ApiWasmTestWasmModuleCompilationBasicTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_finish_module_compilation_closure(
        this: *mut Self,
        __f: *mut FinishModuleCompilationClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const FinishModuleCompilationClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_finish_module_compilation_closure);
        (*this).__policy = __policy::__create::<FinishModuleCompilationClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut FinishModuleCompilationClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<FinishModuleCompilationClosure>()) as *mut FinishModuleCompilationClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_2(
        this: *mut Self,
        __f: *mut ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_wasm_module_object_2);
        (*this).__policy = __policy::__create::<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure>())
                    as *mut ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_stream_finish_stream_in_api_interrupt_is_deferred_closure(
        this: *mut Self,
        __f: *mut RunStreamFinishStreamInApiInterruptIsDeferredClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunStreamFinishStreamInApiInterruptIsDeferredClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_run_stream_finish_stream_in_api_interrupt_is_deferred_closure);
        (*this).__policy = __policy::__create::<RunStreamFinishStreamInApiInterruptIsDeferredClosure_3>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut RunStreamFinishStreamInApiInterruptIsDeferredClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RunStreamFinishStreamInApiInterruptIsDeferredClosure_3>())
                    as *mut RunStreamFinishStreamInApiInterruptIsDeferredClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_stream_finish_stream_in_api_interrupt_is_deferred_closure_2(
        this: *mut Self,
        __f: *mut RunStreamFinishStreamInApiInterruptIsDeferredClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunStreamFinishStreamInApiInterruptIsDeferredClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_run_stream_finish_stream_in_api_interrupt_is_deferred_closure_2);
        (*this).__policy = __policy::__create::<RunStreamFinishStreamInApiInterruptIsDeferredClosure_4>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut RunStreamFinishStreamInApiInterruptIsDeferredClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RunStreamFinishStreamInApiInterruptIsDeferredClosure_4>())
                    as *mut RunStreamFinishStreamInApiInterruptIsDeferredClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_stream_test_destroy_during_deserialization_finish_closure(
        this: *mut Self,
        __f: *mut RunStreamTestDestroyDuringDeserializationFinishClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunStreamTestDestroyDuringDeserializationFinishClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_run_stream_test_destroy_during_deserialization_finish_closure);
        (*this).__policy = __policy::__create::<RunStreamTestDestroyDuringDeserializationFinishClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut RunStreamTestDestroyDuringDeserializationFinishClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RunStreamTestDestroyDuringDeserializationFinishClosure_2>())
                    as *mut RunStreamTestDestroyDuringDeserializationFinishClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut CompiledWasmModule)> {
    #[inline]
    pub unsafe fn __call_func_wasm_streaming_more_functions_can_be_serialized_callback_closure(
        __buf: *const __policy_storage,
        __args: *mut CompiledWasmModule,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure;
        __invoke_r_void_move_2::<WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure, CompiledWasmModule>(
            func, __args,
        );
    }

    #[inline]
    pub unsafe fn construct_from_wasm_streaming_more_functions_can_be_serialized_callback_closure(
        this: *mut Self,
        __f: *mut WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_wasm_streaming_more_functions_can_be_serialized_callback_closure);
        (*this).__policy = __policy::__create::<WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure>());
        }
    }
}

impl __policy_func_131 {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_isolate_gc_type(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: GCType,
        __args_4: GCCallbackFlags,
    ) {
        let func = *(*__buf).__large() as *mut GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure;
        __invoke_r_void_ref::<
            GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure,
            *mut Isolate,
            GCType,
            GCCallbackFlags,
        >(func, __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_isolate_gc_type_2(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: GCType,
        __args_4: GCCallbackFlags,
    ) {
        let func = *(*__buf).__large() as *mut GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2;
        __invoke_r_void_ref::<
            GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2,
            *mut Isolate,
            GCType,
            GCCallbackFlags,
        >(func, __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_isolate_gc_type_3(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: GCType,
        __args_4: GCCallbackFlags,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure;
        __invoke_r_void_ref::<
            GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure,
            *mut Isolate,
            GCType,
            GCCallbackFlags,
        >(func, __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_isolate_gc_type_4(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: GCType,
        __args_4: GCCallbackFlags,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure_2;
        __invoke_r_void_ref::<
            GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure_2,
            *mut Isolate,
            GCType,
            GCCallbackFlags,
        >(func, __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_isolate_gc_type_5(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: GCType,
        __args_4: GCCallbackFlags,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure;
        __invoke_r_void_ref::<
            GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure,
            *mut Isolate,
            GCType,
            GCCallbackFlags,
        >(func, __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_isolate_gc_type_6(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: GCType,
        __args_4: GCCallbackFlags,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure_2;
        __invoke_r_void_ref::<
            GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure_2,
            *mut Isolate,
            GCType,
            GCCallbackFlags,
        >(func, __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_isolate_gc_type);
        (*this).__policy = __policy::__create::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure>())
                    as *mut GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_2(
        this: *mut Self,
        __f: *mut GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_isolate_gc_type_2);
        (*this).__policy = __policy::__create::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2>())
                    as *mut GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_3(
        this: *mut Self,
        __f: *mut GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_isolate_gc_type_3);
        (*this).__policy = __policy::__create::<GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure>())
                    as *mut GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_4(
        this: *mut Self,
        __f: *mut GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_isolate_gc_type_4);
        (*this).__policy = __policy::__create::<GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure_2>())
                    as *mut GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_5(
        this: *mut Self,
        __f: *mut GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_isolate_gc_type_5);
        (*this).__policy =
            __policy::__create::<GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure>(),
                ) as *mut GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_6(
        this: *mut Self,
        __f: *mut GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_isolate_gc_type_6);
        (*this).__policy =
            __policy::__create::<GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure_2,
                >())
                    as *mut GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut ModuleCachingInterface)> {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_module_caching_interface(
        __buf: *const __policy_storage,
        __args: *mut ModuleCachingInterface,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure;
        __invoke_r_void_3::<
            *mut ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure,
            *mut ModuleCachingInterface,
            ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure,
            *mut ModuleCachingInterface,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_run_stream_finish_stream_in_api_interrupt_is_deferred_closure(
        __buf: *const __policy_storage,
        __args: *mut ModuleCachingInterface,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut RunStreamFinishStreamInApiInterruptIsDeferredClosure;
        __invoke_r_void_3::<
            *mut RunStreamFinishStreamInApiInterruptIsDeferredClosure,
            *mut ModuleCachingInterface,
            RunStreamFinishStreamInApiInterruptIsDeferredClosure,
            *mut ModuleCachingInterface,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_run_stream_finish_stream_in_api_interrupt_is_deferred_closure_2(
        __buf: *const __policy_storage,
        __args: *mut ModuleCachingInterface,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut RunStreamFinishStreamInApiInterruptIsDeferredClosure_2;
        __invoke_r_void_3::<
            *mut RunStreamFinishStreamInApiInterruptIsDeferredClosure_2,
            *mut ModuleCachingInterface,
            RunStreamFinishStreamInApiInterruptIsDeferredClosure_2,
            *mut ModuleCachingInterface,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_run_stream_test_destroy_during_deserialization_finish_closure(
        __buf: *const __policy_storage,
        __args: *mut ModuleCachingInterface,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut RunStreamTestDestroyDuringDeserializationFinishClosure;
        __invoke_r_void_3::<
            *mut RunStreamTestDestroyDuringDeserializationFinishClosure,
            *mut ModuleCachingInterface,
            RunStreamTestDestroyDuringDeserializationFinishClosure,
            *mut ModuleCachingInterface,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_finish_stream_with_cached_module_bytes_closure(
        __buf: *const __policy_storage,
        __args: *mut ModuleCachingInterface,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut FinishStreamWithCachedModuleBytesClosure;
        __invoke_r_void_3::<
            *mut FinishStreamWithCachedModuleBytesClosure,
            *mut ModuleCachingInterface,
            FinishStreamWithCachedModuleBytesClosure,
            *mut ModuleCachingInterface,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_module_caching_interface);
        (*this).__policy = __policy::__create::<ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure>())
                    as *mut ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_stream_finish_stream_in_api_interrupt_is_deferred_closure(
        this: *mut Self,
        __f: *mut RunStreamFinishStreamInApiInterruptIsDeferredClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunStreamFinishStreamInApiInterruptIsDeferredClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_stream_finish_stream_in_api_interrupt_is_deferred_closure);
        (*this).__policy = __policy::__create::<RunStreamFinishStreamInApiInterruptIsDeferredClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut RunStreamFinishStreamInApiInterruptIsDeferredClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RunStreamFinishStreamInApiInterruptIsDeferredClosure>())
                    as *mut RunStreamFinishStreamInApiInterruptIsDeferredClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_stream_finish_stream_in_api_interrupt_is_deferred_closure_2(
        this: *mut Self,
        __f: *mut RunStreamFinishStreamInApiInterruptIsDeferredClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunStreamFinishStreamInApiInterruptIsDeferredClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_stream_finish_stream_in_api_interrupt_is_deferred_closure_2);
        (*this).__policy = __policy::__create::<RunStreamFinishStreamInApiInterruptIsDeferredClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut RunStreamFinishStreamInApiInterruptIsDeferredClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RunStreamFinishStreamInApiInterruptIsDeferredClosure_2>())
                    as *mut RunStreamFinishStreamInApiInterruptIsDeferredClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_stream_test_destroy_during_deserialization_finish_closure(
        this: *mut Self,
        __f: *mut RunStreamTestDestroyDuringDeserializationFinishClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunStreamTestDestroyDuringDeserializationFinishClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_stream_test_destroy_during_deserialization_finish_closure);
        (*this).__policy = __policy::__create::<RunStreamTestDestroyDuringDeserializationFinishClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut RunStreamTestDestroyDuringDeserializationFinishClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RunStreamTestDestroyDuringDeserializationFinishClosure>())
                    as *mut RunStreamTestDestroyDuringDeserializationFinishClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_finish_stream_with_cached_module_bytes_closure(
        this: *mut Self,
        __f: *mut FinishStreamWithCachedModuleBytesClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const FinishStreamWithCachedModuleBytesClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_finish_stream_with_cached_module_bytes_closure);
        (*this).__policy = __policy::__create::<FinishStreamWithCachedModuleBytesClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut FinishStreamWithCachedModuleBytesClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<FinishStreamWithCachedModuleBytesClosure>())
                    as *mut FinishStreamWithCachedModuleBytesClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func_134 {
    pub unsafe fn __call_func_plain_code_assembler_tester_closure_3(
        p0: *const __policy_storage,
        p1: Builtin,
        p2: *mut Handle<Code>,
    ) {
        Self::__call_func_6::<Builtin, Handle<Code>, CodeAssemblerTesterClosure_6>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_code_assembler_tester_closure_3(
        this: *mut Self,
        __f: *mut CodeAssemblerTesterClosure_6,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CodeAssemblerTesterClosure_6>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_code_assembler_tester_closure_3);
        (*this).__policy = __policy::__create::<CodeAssemblerTesterClosure_6>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeAssemblerTesterClosure_6, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeAssemblerTesterClosure_6>()) as *mut CodeAssemblerTesterClosure_6,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)> {
    #[inline]
    pub unsafe fn __call_func_code_assembler_tester_closure_code_assembler_state_3(
        __buf: *const __policy_storage,
        __args: *mut CodeAssemblerState,
    ) {
    }

    #[inline]
    pub unsafe fn construct_from_code_assembler_tester_closure_3(
        this: *mut Self,
        __f: *mut CodeAssemblerTesterClosure_9,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CodeAssemblerTesterClosure_9>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_code_assembler_tester_closure_code_assembler_state_3);
        (*this).__policy = __policy::__create::<CodeAssemblerTesterClosure_9>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut CodeAssemblerTesterClosure_9;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<CodeAssemblerTesterClosure_9>());
        }
    }
}

impl __policy_func_171 {
    #[inline]
    pub unsafe fn __call_func_test_allocation_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocationClosure<CSATestRunner>;
        __invoke_r_void_3::<
            *mut TestAllocationClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestAllocationClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_simple_add_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestSimpleAddClosure<CSATestRunner>;
        __invoke_r_void_3::<
            *mut TestSimpleAddClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestSimpleAddClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_simple_update_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestSimpleUpdateClosure<CSATestRunner>;
        __invoke_r_void_3::<
            *mut TestSimpleUpdateClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestSimpleUpdateClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_simple_delete_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestSimpleDeleteClosure<CSATestRunner>;
        __invoke_r_void_3::<
            *mut TestSimpleDeleteClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestSimpleDeleteClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_add_at_boundaries_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAddAtBoundariesClosure<CSATestRunner>;
        __invoke_r_void_3::<
            *mut TestAddAtBoundariesClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestAddAtBoundariesClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_update_at_boundaries_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestUpdateAtBoundariesClosure<CSATestRunner>;
        __invoke_r_void_3::<
            *mut TestUpdateAtBoundariesClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestUpdateAtBoundariesClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_delete_at_boundaries_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestDeleteAtBoundariesClosure<CSATestRunner>;
        __invoke_r_void_3::<
            *mut TestDeleteAtBoundariesClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestDeleteAtBoundariesClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_overwrite_present_at_boundaries_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TestOverwritePresentAtBoundariesClosure<CSATestRunner>;
        __invoke_r_void_3::<
            *mut TestOverwritePresentAtBoundariesClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestOverwritePresentAtBoundariesClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_empty_closure_csa_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut SharedSwissTableTestsTestEmptyClosure<CSATestRunner>;
        __invoke_r_void_3::<
            *mut SharedSwissTableTestsTestEmptyClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            SharedSwissTableTestsTestEmptyClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_empty_closure_csa_test_runner_2(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut SharedSwissTableTestsTestEmptyClosure_2<CSATestRunner>;
        __invoke_r_void_3::<
            *mut SharedSwissTableTestsTestEmptyClosure_2<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            SharedSwissTableTestsTestEmptyClosure_2<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_empty_closure_csa_test_runner_3(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut SharedSwissTableTestsTestEmptyClosure_3<CSATestRunner>;
        __invoke_r_void_3::<
            *mut SharedSwissTableTestsTestEmptyClosure_3<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            SharedSwissTableTestsTestEmptyClosure_3<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_empty_closure_csa_test_runner_4(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut SharedSwissTableTestsTestEmptyClosure_4<CSATestRunner>;
        __invoke_r_void_3::<
            *mut SharedSwissTableTestsTestEmptyClosure_4<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            SharedSwissTableTestsTestEmptyClosure_4<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_empty_closure_csa_test_runner_5(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut SharedSwissTableTestsTestEmptyClosure_5<CSATestRunner>;
        __invoke_r_void_3::<
            *mut SharedSwissTableTestsTestEmptyClosure_5<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            SharedSwissTableTestsTestEmptyClosure_5<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_resize1_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestResize1Closure<CSATestRunner>;
        __invoke_r_void_3::<
            *mut TestResize1Closure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestResize1Closure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_resize2_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestResize2Closure<CSATestRunner>;
        __invoke_r_void_3::<
            *mut TestResize2Closure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestResize2Closure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_at_full_capacity_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAtFullCapacityClosure<CSATestRunner>;
        __invoke_r_void_3::<
            *mut TestAtFullCapacityClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestAtFullCapacityClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_same_h2_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestSameH2Closure<CSATestRunner>;
        __invoke_r_void_3::<
            *mut TestSameH2Closure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestSameH2Closure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_re_add_same_key_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestReAddSameKeyClosure<CSATestRunner>;
        __invoke_r_void_3::<
            *mut TestReAddSameKeyClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestReAddSameKeyClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_beyond_initial_group_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestBeyondInitialGroupClosure<CSATestRunner>;
        __invoke_r_void_3::<
            *mut TestBeyondInitialGroupClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestBeyondInitialGroupClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_rehash_inplace_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRehashInplaceClosure<CSATestRunner>;
        __invoke_r_void_3::<
            *mut TestRehashInplaceClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestRehashInplaceClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_shrink_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestShrinkClosure<CSATestRunner>;
        __invoke_r_void_3::<
            *mut TestShrinkClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestShrinkClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_shrink_to_initial_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestShrinkToInitialClosure<CSATestRunner>;
        __invoke_r_void_3::<
            *mut TestShrinkToInitialClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestShrinkToInitialClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_shrink_on_delete_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestShrinkOnDeleteClosure<CSATestRunner>;
        __invoke_r_void_3::<
            *mut TestShrinkOnDeleteClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestShrinkOnDeleteClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_test_allocation_closure(
        this: *mut Self,
        __f: *mut TestAllocationClosure<CSATestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestAllocationClosure<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_allocation_closure);
        (*this).__policy = __policy::__create::<TestAllocationClosure<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestAllocationClosure<CSATestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestAllocationClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_simple_add_closure(
        this: *mut Self,
        __f: *mut TestSimpleAddClosure<CSATestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestSimpleAddClosure<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_simple_add_closure);
        (*this).__policy = __policy::__create::<TestSimpleAddClosure<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestSimpleAddClosure<CSATestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestSimpleAddClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_simple_update_closure(
        this: *mut Self,
        __f: *mut TestSimpleUpdateClosure<CSATestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestSimpleUpdateClosure<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_simple_update_closure);
        (*this).__policy = __policy::__create::<TestSimpleUpdateClosure<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestSimpleUpdateClosure<CSATestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestSimpleUpdateClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_simple_delete_closure(
        this: *mut Self,
        __f: *mut TestSimpleDeleteClosure<CSATestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestSimpleDeleteClosure<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_simple_delete_closure);
        (*this).__policy = __policy::__create::<TestSimpleDeleteClosure<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestSimpleDeleteClosure<CSATestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestSimpleDeleteClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_add_at_boundaries_closure(
        this: *mut Self,
        __f: *mut TestAddAtBoundariesClosure<CSATestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestAddAtBoundariesClosure<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_add_at_boundaries_closure);
        (*this).__policy = __policy::__create::<TestAddAtBoundariesClosure<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestAddAtBoundariesClosure<CSATestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestAddAtBoundariesClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_update_at_boundaries_closure(
        this: *mut Self,
        __f: *mut TestUpdateAtBoundariesClosure<CSATestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestUpdateAtBoundariesClosure<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_update_at_boundaries_closure);
        (*this).__policy = __policy::__create::<TestUpdateAtBoundariesClosure<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestUpdateAtBoundariesClosure<CSATestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestUpdateAtBoundariesClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_delete_at_boundaries_closure(
        this: *mut Self,
        __f: *mut TestDeleteAtBoundariesClosure<CSATestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestDeleteAtBoundariesClosure<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_delete_at_boundaries_closure);
        (*this).__policy = __policy::__create::<TestDeleteAtBoundariesClosure<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut TestDeleteAtBoundariesClosure<CSATestRunner>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TestDeleteAtBoundariesClosure<CSATestRunner>>())
                    as *mut TestDeleteAtBoundariesClosure<CSATestRunner>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_overwrite_present_at_boundaries_closure(
        this: *mut Self,
        __f: *mut TestOverwritePresentAtBoundariesClosure<CSATestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestOverwritePresentAtBoundariesClosure<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_overwrite_present_at_boundaries_closure);
        (*this).__policy = __policy::__create::<TestOverwritePresentAtBoundariesClosure<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestOverwritePresentAtBoundariesClosure<CSATestRunner>;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<TestOverwritePresentAtBoundariesClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure(
        this: *mut Self,
        __f: *mut SharedSwissTableTestsTestEmptyClosure<CSATestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SharedSwissTableTestsTestEmptyClosure<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_empty_closure_csa_test_runner);
        (*this).__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SharedSwissTableTestsTestEmptyClosure<CSATestRunner>;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_2(
        this: *mut Self,
        __f: *mut SharedSwissTableTestsTestEmptyClosure_2<CSATestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SharedSwissTableTestsTestEmptyClosure_2<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_empty_closure_csa_test_runner_2);
        (*this).__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure_2<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SharedSwissTableTestsTestEmptyClosure_2<CSATestRunner>;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure_2<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_3(
        this: *mut Self,
        __f: *mut SharedSwissTableTestsTestEmptyClosure_3<CSATestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SharedSwissTableTestsTestEmptyClosure_3<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_empty_closure_csa_test_runner_3);
        (*this).__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure_3<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SharedSwissTableTestsTestEmptyClosure_3<CSATestRunner>;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure_3<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_4(
        this: *mut Self,
        __f: *mut SharedSwissTableTestsTestEmptyClosure_4<CSATestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SharedSwissTableTestsTestEmptyClosure_4<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_empty_closure_csa_test_runner_4);
        (*this).__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure_4<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SharedSwissTableTestsTestEmptyClosure_4<CSATestRunner>;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure_4<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_5(
        this: *mut Self,
        __f: *mut SharedSwissTableTestsTestEmptyClosure_5<CSATestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SharedSwissTableTestsTestEmptyClosure_5<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_empty_closure_csa_test_runner_5);
        (*this).__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure_5<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SharedSwissTableTestsTestEmptyClosure_5<CSATestRunner>;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure_5<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_resize1_closure(this: *mut Self, __f: *mut TestResize1Closure<CSATestRunner>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestResize1Closure<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_resize1_closure);
        (*this).__policy = __policy::__create::<TestResize1Closure<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestResize1Closure<CSATestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestResize1Closure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_resize2_closure(this: *mut Self, __f: *mut TestResize2Closure<CSATestRunner>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestResize2Closure<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_resize2_closure);
        (*this).__policy = __policy::__create::<TestResize2Closure<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestResize2Closure<CSATestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestResize2Closure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_at_full_capacity_closure(
        this: *mut Self,
        __f: *mut TestAtFullCapacityClosure<CSATestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestAtFullCapacityClosure<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_at_full_capacity_closure);
        (*this).__policy = __policy::__create::<TestAtFullCapacityClosure<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestAtFullCapacityClosure<CSATestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestAtFullCapacityClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_same_h2_closure(this: *mut Self, __f: *mut TestSameH2Closure<CSATestRunner>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestSameH2Closure<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_same_h2_closure);
        (*this).__policy = __policy::__create::<TestSameH2Closure<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut TestSameH2Closure<CSATestRunner>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TestSameH2Closure<CSATestRunner>>())
                    as *mut TestSameH2Closure<CSATestRunner>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_re_add_same_key_closure(
        this: *mut Self,
        __f: *mut TestReAddSameKeyClosure<CSATestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestReAddSameKeyClosure<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_re_add_same_key_closure);
        (*this).__policy = __policy::__create::<TestReAddSameKeyClosure<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestReAddSameKeyClosure<CSATestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestReAddSameKeyClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_beyond_initial_group_closure(
        this: *mut Self,
        __f: *mut TestBeyondInitialGroupClosure<CSATestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestBeyondInitialGroupClosure<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_beyond_initial_group_closure);
        (*this).__policy = __policy::__create::<TestBeyondInitialGroupClosure<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestBeyondInitialGroupClosure<CSATestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestBeyondInitialGroupClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_rehash_inplace_closure(
        this: *mut Self,
        __f: *mut TestRehashInplaceClosure<CSATestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestRehashInplaceClosure<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_rehash_inplace_closure);
        (*this).__policy = __policy::__create::<TestRehashInplaceClosure<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestRehashInplaceClosure<CSATestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestRehashInplaceClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_shrink_closure(this: *mut Self, __f: *mut TestShrinkClosure<CSATestRunner>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestShrinkClosure<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_shrink_closure);
        (*this).__policy = __policy::__create::<TestShrinkClosure<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestShrinkClosure<CSATestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestShrinkClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_shrink_to_initial_closure(
        this: *mut Self,
        __f: *mut TestShrinkToInitialClosure<CSATestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestShrinkToInitialClosure<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_shrink_to_initial_closure);
        (*this).__policy = __policy::__create::<TestShrinkToInitialClosure<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestShrinkToInitialClosure<CSATestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestShrinkToInitialClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_shrink_on_delete_closure(
        this: *mut Self,
        __f: *mut TestShrinkOnDeleteClosure<CSATestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestShrinkOnDeleteClosure<CSATestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_shrink_on_delete_closure);
        (*this).__policy = __policy::__create::<TestShrinkOnDeleteClosure<CSATestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestShrinkOnDeleteClosure<CSATestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestShrinkOnDeleteClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_172 {
    #[inline]
    pub unsafe fn __call_func_test_allocation_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocationClosure<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut TestAllocationClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestAllocationClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_simple_add_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestSimpleAddClosure<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut TestSimpleAddClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestSimpleAddClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_simple_update_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestSimpleUpdateClosure<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut TestSimpleUpdateClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestSimpleUpdateClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_simple_delete_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestSimpleDeleteClosure<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut TestSimpleDeleteClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestSimpleDeleteClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_add_at_boundaries_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAddAtBoundariesClosure<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut TestAddAtBoundariesClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestAddAtBoundariesClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_update_at_boundaries_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TestUpdateAtBoundariesClosure<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut TestUpdateAtBoundariesClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestUpdateAtBoundariesClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_delete_at_boundaries_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TestDeleteAtBoundariesClosure<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut TestDeleteAtBoundariesClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestDeleteAtBoundariesClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_overwrite_present_at_boundaries_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_empty_closure_runtime_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_empty_closure_runtime_test_runner_2(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_empty_closure_runtime_test_runner_3(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_empty_closure_runtime_test_runner_4(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_empty_closure_runtime_test_runner_5(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_resize1_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestResize1Closure<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut TestResize1Closure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestResize1Closure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_resize2_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestResize2Closure<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut TestResize2Closure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestResize2Closure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_at_full_capacity_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAtFullCapacityClosure<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut TestAtFullCapacityClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestAtFullCapacityClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_same_h2_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestSameH2Closure<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut TestSameH2Closure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestSameH2Closure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_re_add_same_key_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestReAddSameKeyClosure<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut TestReAddSameKeyClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestReAddSameKeyClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_beyond_initial_group_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TestBeyondInitialGroupClosure<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut TestBeyondInitialGroupClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestBeyondInitialGroupClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_rehash_inplace_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRehashInplaceClosure<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut TestRehashInplaceClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestRehashInplaceClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_shrink_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestShrinkClosure<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut TestShrinkClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestShrinkClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_shrink_to_initial_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestShrinkToInitialClosure<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut TestShrinkToInitialClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestShrinkToInitialClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_shrink_on_delete_closure(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestShrinkOnDeleteClosure<RuntimeTestRunner>;
        __invoke_r_void_3::<
            *mut TestShrinkOnDeleteClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestShrinkOnDeleteClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_test_allocation_closure(
        this: *mut Self,
        __f: *mut TestAllocationClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestAllocationClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_allocation_closure);
        (*this).__policy = __policy::__create::<TestAllocationClosure<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestAllocationClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestAllocationClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_simple_add_closure(
        this: *mut Self,
        __f: *mut TestSimpleAddClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestSimpleAddClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_simple_add_closure);
        (*this).__policy = __policy::__create::<TestSimpleAddClosure<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestSimpleAddClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestSimpleAddClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_simple_update_closure(
        this: *mut Self,
        __f: *mut TestSimpleUpdateClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestSimpleUpdateClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_simple_update_closure);
        (*this).__policy = __policy::__create::<TestSimpleUpdateClosure<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestSimpleUpdateClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestSimpleUpdateClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_simple_delete_closure(
        this: *mut Self,
        __f: *mut TestSimpleDeleteClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestSimpleDeleteClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_simple_delete_closure);
        (*this).__policy = __policy::__create::<TestSimpleDeleteClosure<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestSimpleDeleteClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestSimpleDeleteClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_add_at_boundaries_closure(
        this: *mut Self,
        __f: *mut TestAddAtBoundariesClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestAddAtBoundariesClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_add_at_boundaries_closure);
        (*this).__policy = __policy::__create::<TestAddAtBoundariesClosure<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestAddAtBoundariesClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestAddAtBoundariesClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_update_at_boundaries_closure(
        this: *mut Self,
        __f: *mut TestUpdateAtBoundariesClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestUpdateAtBoundariesClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_update_at_boundaries_closure);
        (*this).__policy = __policy::__create::<TestUpdateAtBoundariesClosure<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestUpdateAtBoundariesClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestUpdateAtBoundariesClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_delete_at_boundaries_closure(
        this: *mut Self,
        __f: *mut TestDeleteAtBoundariesClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestDeleteAtBoundariesClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_delete_at_boundaries_closure);
        (*this).__policy = __policy::__create::<TestDeleteAtBoundariesClosure<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut TestDeleteAtBoundariesClosure<RuntimeTestRunner>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TestDeleteAtBoundariesClosure<RuntimeTestRunner>>())
                    as *mut TestDeleteAtBoundariesClosure<RuntimeTestRunner>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_overwrite_present_at_boundaries_closure(
        this: *mut Self,
        __f: *mut TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_overwrite_present_at_boundaries_closure);
        (*this).__policy = __policy::__create::<TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure(
        this: *mut Self,
        __f: *mut SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_empty_closure_runtime_test_runner);
        (*this).__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_2(
        this: *mut Self,
        __f: *mut SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_empty_closure_runtime_test_runner_2);
        (*this).__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_3(
        this: *mut Self,
        __f: *mut SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_empty_closure_runtime_test_runner_3);
        (*this).__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_4(
        this: *mut Self,
        __f: *mut SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_empty_closure_runtime_test_runner_4);
        (*this).__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_5(
        this: *mut Self,
        __f: *mut SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_empty_closure_runtime_test_runner_5);
        (*this).__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_resize1_closure(
        this: *mut Self,
        __f: *mut TestResize1Closure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestResize1Closure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_resize1_closure);
        (*this).__policy = __policy::__create::<TestResize1Closure<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestResize1Closure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestResize1Closure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_resize2_closure(
        this: *mut Self,
        __f: *mut TestResize2Closure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestResize2Closure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_resize2_closure);
        (*this).__policy = __policy::__create::<TestResize2Closure<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestResize2Closure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestResize2Closure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_at_full_capacity_closure(
        this: *mut Self,
        __f: *mut TestAtFullCapacityClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestAtFullCapacityClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_at_full_capacity_closure);
        (*this).__policy = __policy::__create::<TestAtFullCapacityClosure<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestAtFullCapacityClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestAtFullCapacityClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_same_h2_closure(this: *mut Self, __f: *mut TestSameH2Closure<RuntimeTestRunner>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestSameH2Closure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_same_h2_closure);
        (*this).__policy = __policy::__create::<TestSameH2Closure<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut TestSameH2Closure<RuntimeTestRunner>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TestSameH2Closure<RuntimeTestRunner>>())
                    as *mut TestSameH2Closure<RuntimeTestRunner>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_re_add_same_key_closure(
        this: *mut Self,
        __f: *mut TestReAddSameKeyClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestReAddSameKeyClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_re_add_same_key_closure);
        (*this).__policy = __policy::__create::<TestReAddSameKeyClosure<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestReAddSameKeyClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestReAddSameKeyClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_beyond_initial_group_closure(
        this: *mut Self,
        __f: *mut TestBeyondInitialGroupClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestBeyondInitialGroupClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_beyond_initial_group_closure);
        (*this).__policy = __policy::__create::<TestBeyondInitialGroupClosure<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestBeyondInitialGroupClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestBeyondInitialGroupClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_rehash_inplace_closure(
        this: *mut Self,
        __f: *mut TestRehashInplaceClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestRehashInplaceClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_rehash_inplace_closure);
        (*this).__policy = __policy::__create::<TestRehashInplaceClosure<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestRehashInplaceClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestRehashInplaceClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_shrink_closure(this: *mut Self, __f: *mut TestShrinkClosure<RuntimeTestRunner>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestShrinkClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_shrink_closure);
        (*this).__policy = __policy::__create::<TestShrinkClosure<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestShrinkClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestShrinkClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_shrink_to_initial_closure(
        this: *mut Self,
        __f: *mut TestShrinkToInitialClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestShrinkToInitialClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_shrink_to_initial_closure);
        (*this).__policy = __policy::__create::<TestShrinkToInitialClosure<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestShrinkToInitialClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestShrinkToInitialClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_shrink_on_delete_closure(
        this: *mut Self,
        __f: *mut TestShrinkOnDeleteClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestShrinkOnDeleteClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_shrink_on_delete_closure);
        (*this).__policy = __policy::__create::<TestShrinkOnDeleteClosure<RuntimeTestRunner>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestShrinkOnDeleteClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestShrinkOnDeleteClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)> {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_json_value(__buf: *const __policy_storage, __args: *mut JsonValue) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LanguageServerMessageGotoDefinitionTestTestBodyClosure;
        __invoke_r_void_move_2::<LanguageServerMessageGotoDefinitionTestTestBodyClosure, JsonValue>(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_json_value_2(__buf: *const __policy_storage, __args: *mut JsonValue) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LanguageServerMessageGotoDefinitionTestTestBodyClosure_2;
        __invoke_r_void_move_2::<LanguageServerMessageGotoDefinitionTestTestBodyClosure_2, JsonValue>(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_json_value_3(__buf: *const __policy_storage, __args: *mut JsonValue) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure;
        __invoke_r_void_move_2::<LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure, JsonValue>(
            func, __args,
        );
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_json_value_4(__buf: *const __policy_storage, __args: *mut JsonValue) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure;
        __invoke_r_void_move_2::<LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure, JsonValue>(
            func, __args,
        );
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_json_value_5(__buf: *const __policy_storage, __args: *mut JsonValue) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure;
        __invoke_r_void_move_2::<LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure, JsonValue>(
            func, __args,
        );
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_json_value_6(__buf: *const __policy_storage, __args: *mut JsonValue) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure;
        __invoke_r_void_move_2::<LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure, JsonValue>(
            func, __args,
        );
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_json_value_7(__buf: *const __policy_storage, __args: *mut JsonValue) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LanguageServerMessageInitializeRequestTestTestBodyClosure;
        __invoke_r_void_move_2::<LanguageServerMessageInitializeRequestTestTestBodyClosure, JsonValue>(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_json_value_8(__buf: *const __policy_storage, __args: *mut JsonValue) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure;
        __invoke_r_void_move_2::<
            LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure,
            JsonValue,
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_json_value_9(__buf: *const __policy_storage, __args: *mut JsonValue) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure;
        __invoke_r_void_move_2::<LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure, JsonValue>(
            func, __args,
        );
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut LanguageServerMessageGotoDefinitionTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LanguageServerMessageGotoDefinitionTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_json_value);
        (*this).__policy = __policy::__create::<LanguageServerMessageGotoDefinitionTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut LanguageServerMessageGotoDefinitionTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<LanguageServerMessageGotoDefinitionTestTestBodyClosure>())
                    as *mut LanguageServerMessageGotoDefinitionTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_2(
        this: *mut Self,
        __f: *mut LanguageServerMessageGotoDefinitionTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LanguageServerMessageGotoDefinitionTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_json_value_2);
        (*this).__policy = __policy::__create::<LanguageServerMessageGotoDefinitionTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut LanguageServerMessageGotoDefinitionTestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<LanguageServerMessageGotoDefinitionTestTestBodyClosure_2>())
                    as *mut LanguageServerMessageGotoDefinitionTestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_3(
        this: *mut Self,
        __f: *mut LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_json_value_3);
        (*this).__policy =
            __policy::__create::<LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure>())
                    as *mut LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_4(
        this: *mut Self,
        __f: *mut LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_json_value_4);
        (*this).__policy = __policy::__create::<LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure>())
                    as *mut LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_5(
        this: *mut Self,
        __f: *mut LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_json_value_5);
        (*this).__policy =
            __policy::__create::<LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small
                as *mut LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_6(
        this: *mut Self,
        __f: *mut LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_json_value_6);
        (*this).__policy = __policy::__create::<LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure>())
                    as *mut LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_7(
        this: *mut Self,
        __f: *mut LanguageServerMessageInitializeRequestTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LanguageServerMessageInitializeRequestTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_json_value_7);
        (*this).__policy = __policy::__create::<LanguageServerMessageInitializeRequestTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut LanguageServerMessageInitializeRequestTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<LanguageServerMessageInitializeRequestTestTestBodyClosure>())
                    as *mut LanguageServerMessageInitializeRequestTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_8(
        this: *mut Self,
        __f: *mut LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_json_value_8);
        (*this).__policy = __policy::__create::<
            LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure,
        >();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure>()) as *mut LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_9(
        this: *mut Self,
        __f: *mut LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_json_value_9);
        (*this).__policy = __policy::__create::<LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure>())
                    as *mut LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut NewIsolateScope)> {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_new_isolate_scope(
        __buf: *const __policy_storage,
        __args: *mut NewIsolateScope,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure;
        __invoke_r_void_3::<
            *mut WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure,
            *mut NewIsolateScope,
            WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure,
            *mut NewIsolateScope,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_new_isolate_scope_2(
        __buf: *const __policy_storage,
        __args: *mut NewIsolateScope,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure_2;
        __invoke_r_void_3::<
            *mut WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure_2,
            *mut NewIsolateScope,
            WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure_2,
            *mut NewIsolateScope,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_new_isolate_scope_3(
        __buf: *const __policy_storage,
        __args: *mut NewIsolateScope,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure;
        __invoke_r_void_3::<
            *mut WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure,
            *mut NewIsolateScope,
            WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure,
            *mut NewIsolateScope,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_new_isolate_scope_4(
        __buf: *const __policy_storage,
        __args: *mut NewIsolateScope,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure_2;
        __invoke_r_void_3::<
            *mut WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure_2,
            *mut NewIsolateScope,
            WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure_2,
            *mut NewIsolateScope,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_new_isolate_scope_5(
        __buf: *const __policy_storage,
        __args: *mut NewIsolateScope,
    ) {
        let func = *(*__buf).__large() as *mut WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure;
        __invoke_r_void_3::<
            *mut WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure,
            *mut NewIsolateScope,
            WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure,
            *mut NewIsolateScope,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_new_isolate_scope_6(
        __buf: *const __policy_storage,
        __args: *mut NewIsolateScope,
    ) {
        let func = *(*__buf).__large() as *mut WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2;
        __invoke_r_void_3::<
            *mut WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2,
            *mut NewIsolateScope,
            WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2,
            *mut NewIsolateScope,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_new_isolate_scope_7(
        __buf: *const __policy_storage,
        __args: *mut NewIsolateScope,
    ) {
        let func = *(*__buf).__large() as *mut WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure;
        __invoke_r_void_3::<
            *mut WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure,
            *mut NewIsolateScope,
            WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure,
            *mut NewIsolateScope,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_new_isolate_scope_8(
        __buf: *const __policy_storage,
        __args: *mut NewIsolateScope,
    ) {
        let func = *(*__buf).__large() as *mut WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2;
        __invoke_r_void_3::<
            *mut WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2,
            *mut NewIsolateScope,
            WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2,
            *mut NewIsolateScope,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_new_isolate_scope);
        (*this).__policy = __policy::__create::<WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_2(
        this: *mut Self,
        __f: *mut WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_new_isolate_scope_2);
        (*this).__policy = __policy::__create::<WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure_2;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_3(
        this: *mut Self,
        __f: *mut WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_new_isolate_scope_3);
        (*this).__policy = __policy::__create::<WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_4(
        this: *mut Self,
        __f: *mut WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_new_isolate_scope_4);
        (*this).__policy = __policy::__create::<WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure_2;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_5(
        this: *mut Self,
        __f: *mut WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_new_isolate_scope_5);
        (*this).__policy = __policy::__create::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure,
                WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>())
                    as *mut WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure,
                WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_6(
        this: *mut Self,
        __f: *mut WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_new_isolate_scope_6);
        (*this).__policy = __policy::__create::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2,
                WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>())
                    as *mut WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2,
                WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_7(
        this: *mut Self,
        __f: *mut WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_new_isolate_scope_7);
        (*this).__policy = __policy::__create::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure,
                WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>())
                    as *mut WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure,
                WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_8(
        this: *mut Self,
        __f: *mut WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_new_isolate_scope_8);
        (*this).__policy = __policy::__create::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2,
                WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>())
                    as *mut WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2,
                WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_173 {
    pub unsafe fn __call_func_plain_test_body_closure_void(
        p0: *const __policy_storage,
        p1: *mut rt::c_void,
        p2: *mut basic_string_view<i8, CharTraitsI8>,
    ) {
        Self::__call_func_6::<
            *mut rt::c_void,
            basic_string_view<i8, CharTraitsI8>,
            IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure_2,
        >(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_void);
        (*this).__policy =
            __policy::__create::<IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure_2>())
                    as *mut IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func_174 {
    pub unsafe fn __call_func_plain_test_body_closure_str(
        p0: *const __policy_storage,
        p1: *const i8,
        p2: i32,
    ) -> *mut rt::c_void {
        Self::__call_func_5::<
            *const i8,
            CrashKeySize,
            *mut rt::c_void,
            IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure,
        >(p0, p1, CrashKeySize::crash_key_size(p2))
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_str);
        (*this).__policy =
            __policy::__create::<IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure>())
                    as *mut IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func_175 {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_usize(
        __buf: *const __policy_storage,
        __args: usize,
    ) -> *mut rt::c_void {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure;
        crate::test_::unittests::copies::lib::type_traits::__invoke_r_void(func, __args)
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_usize);
        (*this).__policy = __policy::__create::<TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure>());
        }
    }
}

impl __policy_func_18 {
    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> *const i8> {
    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_38 {
    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_39 {
    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, i32)> {
    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn call_embedder_stack_state(this: *const Self, __args: EmbedderStackState) {
        rt::known((*this).__func)(&raw const (*this).__buf, __args as i32);
    }
}

impl __policy_func_127 {
    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_129 {
    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_167 {
    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl function<*mut VectorI32Allocator> {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn new_fn() -> Self {
        Self { __f: __policy_func::<unsafe fn(*mut VectorI32Allocator, *const __policy_storage)>::new_2() }
    }

    #[inline]
    pub unsafe fn new_copy_fn(p1: *const Self) -> Self {
        Self {
            __f: __policy_func::<unsafe fn(*mut VectorI32Allocator, *const __policy_storage)>::new_copy_2(
                &raw const (*p1).__f,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_move_fn(p1: *mut Self) -> Self {
        Self {
            __f: __policy_func::<unsafe fn(*mut VectorI32Allocator, *const __policy_storage)>::new_move_2(
                &raw mut (*p1).__f,
            ),
        }
    }

    #[inline]
    pub unsafe fn assign_mutrtcvoid_fn(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        __policy_func::<unsafe fn(*mut VectorI32Allocator, *const __policy_storage)>::assign_2(
            &raw mut (*this).__f,
            std::ptr::null_mut::<rt::c_void>(),
        );
        this
    }

    #[inline]
    pub unsafe fn destroy_fn(this: *mut Self) {
        __policy_func::<unsafe fn(*mut VectorI32Allocator, *const __policy_storage)>::destroy_2(&raw mut (*this).__f);
    }
}

impl function<*mut VectorU32Allocator> {
    #[inline]
    pub unsafe fn new_fn() -> Self {
        Self { __f: __policy_func::<unsafe fn(*mut VectorU32Allocator, *const __policy_storage)>::new_2() }
    }

    #[inline]
    pub unsafe fn new_fn_2() -> Self {
        Self { __f: __policy_func::<unsafe fn(*mut VectorU32Allocator, *const __policy_storage)>::new_3() }
    }

    #[inline]
    pub unsafe fn new_copy_fn(p1: *const Self) -> Self {
        Self {
            __f: __policy_func::<unsafe fn(*mut VectorU32Allocator, *const __policy_storage)>::new_copy_2(
                &raw const (*p1).__f,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy_fn_2(p1: *const Self) -> Self {
        Self {
            __f: __policy_func::<unsafe fn(*mut VectorU32Allocator, *const __policy_storage)>::new_copy_3(
                &raw const (*p1).__f,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_move_fn(p1: *mut Self) -> Self {
        Self {
            __f: __policy_func::<unsafe fn(*mut VectorU32Allocator, *const __policy_storage)>::new_move_2(
                &raw mut (*p1).__f,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_move_fn_2(p1: *mut Self) -> Self {
        Self {
            __f: __policy_func::<unsafe fn(*mut VectorU32Allocator, *const __policy_storage)>::new_move_3(
                &raw mut (*p1).__f,
            ),
        }
    }

    #[inline]
    pub unsafe fn assign_mutrtcvoid_fn(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        __policy_func::<unsafe fn(*mut VectorU32Allocator, *const __policy_storage)>::assign_2(
            &raw mut (*this).__f,
            std::ptr::null_mut::<rt::c_void>(),
        );
        this
    }

    #[inline]
    pub unsafe fn assign_mutrtcvoid_fn_2(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        __policy_func::<unsafe fn(*mut VectorU32Allocator, *const __policy_storage)>::assign_3(
            &raw mut (*this).__f,
            std::ptr::null_mut::<rt::c_void>(),
        );
        this
    }

    #[inline]
    pub unsafe fn destroy_fn(this: *mut Self) {
        __policy_func::<unsafe fn(*mut VectorU32Allocator, *const __policy_storage)>::destroy_2(&raw mut (*this).__f);
    }

    #[inline]
    pub unsafe fn destroy_fn_2(this: *mut Self) {
        __policy_func::<unsafe fn(*mut VectorU32Allocator, *const __policy_storage)>::destroy_3(&raw mut (*this).__f);
    }
}

impl function_6 {
    #[inline]
    pub unsafe fn from_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __f: __policy_func::<unsafe fn(*const __policy_storage)>::new() }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __f: *mut Self) -> *mut Self {
        __policy_func::<unsafe fn(*const __policy_storage)>::assign_move_fn(&raw mut (*this).__f, &raw mut (*__f).__f);
        this
    }

    #[inline]
    pub unsafe fn assign_move_test_body_closure(
        this: *mut Self,
        __f: *mut GTestTestAdaptorTestBodyClosure,
    ) -> *mut Self {
        {
            rt::temp!(t, Self);
            Self::construct::<GTestTestAdaptorTestBodyClosure>(t.p(), *__f);
            Self::swap(t.live(), this);
        }
        this
    }

    #[inline]
    pub unsafe fn assign_move_action_adaptor(
        this: *mut Self,
        __f: *mut TypedExpectationActionAdaptor<Self>,
    ) -> *mut Self {
        {
            rt::temp!(t, Self);
            Self::construct_2::<TypedExpectationActionAdaptor<Self>>(
                t.p(),
                TypedExpectationActionAdaptor::<Self>::new_move(__f),
            );
            Self::swap(t.live(), this);
        }
        this
    }
}

impl function_74 {
    #[inline]
    pub unsafe fn from_mutrtcvoid(p1: *mut rt::c_void) -> Self { Self { __f: __policy_func_124::new() } }
}

impl function_119 {
    #[inline]
    pub unsafe fn from_mutrtcvoid(p1: *mut rt::c_void) -> Self { Self { __f: __policy_func_174::new() } }
}

impl function_11<i32> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self { Self { __f: __policy_func_28::new_copy(&raw const (*p1).__f) } }

    /// function invocation:
    #[inline]
    pub unsafe fn call(this: *const Self, __args: i32, __args_2: isize, __args_3: f32, __args_4: f64) -> f64 {
        __policy_func_28::call_move_move(&raw const (*this).__f, __args, __args_2, __args_3, __args_4)
    }
}

impl function<*const __policy_storage, i32> {
    #[inline]
    pub unsafe fn call_embedder_stack_state(this: *const Self, __args: EmbedderStackState) {
        __policy_func::<unsafe fn(*const __policy_storage, i32)>::call_embedder_stack_state(
            &raw const (*this).__f,
            __args,
        );
    }
}

impl function_75 {
    #[inline]
    pub unsafe fn call_native_module(this: *const Self, mut __args: shared_ptr<NativeModule>) {
        let _args = rt::guard(&raw mut __args);
        __policy_func_126::call_5(&raw const (*this).__f, &raw mut __args);
    }
}

impl function_78 {
    #[inline]
    pub unsafe fn call_task(
        this: *const Self,
        mut __args: UniquePtrTask,
        __args_2: f64,
        __args_3: *const SourceLocation,
    ) {
        let _args = rt::guard(&raw mut __args);
        __policy_func_129::call_7(&raw const (*this).__f, &raw mut __args, __args_2, __args_3);
    }
}

impl rt::Destroy for function<*const __policy_storage, *const Graph> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *const Graph>) {
        function::<*const __policy_storage, *const Graph>::destroy(this)
    }
}

impl rt::Destroy for function_75 {
    #[inline(always)]
    unsafe fn destroy(this: *mut function_75) { function_75::destroy(this) }
}

impl rt::Destroy for function<*const __policy_storage, usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, usize>) {
        function::<*const __policy_storage, usize>::destroy(this)
    }
}

impl rt::Destroy for function_116 {
    #[inline(always)]
    unsafe fn destroy(this: *mut function_116) { function_116::destroy(this) }
}

impl rt::Destroy for function_117 {
    #[inline(always)]
    unsafe fn destroy(this: *mut function_117) { function_117::destroy(this) }
}

impl rt::Destroy for function<*const __policy_storage, *mut NewIsolateScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut NewIsolateScope>) {
        function::<*const __policy_storage, *mut NewIsolateScope>::destroy(this)
    }
}

impl __hash_impl_2<InlineCacheState> {
    #[inline]
    pub unsafe fn call(self, __v: InlineCacheState) -> usize {
        __hash_impl::<i32> { _empty: 0, _of: std::marker::PhantomData }.call(__v as i32)
    }
}

impl __hash_impl_2<ScriptType> {
    #[inline]
    pub unsafe fn call(self, __v: ScriptType) -> usize {
        __hash_impl::<i32> { _empty: 0, _of: std::marker::PhantomData }.call(__v as i32)
    }
}

impl __hash_impl<i32> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

impl hash<i32> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: Self) -> *mut Self {
        __hash_impl::<i32>::assign(
            this as *mut __hash_impl<i32>,
            __hash_impl::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        this
    }
}

#[inline]
pub unsafe fn invoke_invoke_mock_closure(
    __f: *mut FuzzingBitGenInvokeMockClosure,
    __args: FastTypeIdType,
    __args_3: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
) {
    __invoke_fast_type_id_type(__f, __args, __args_3);
}

#[inline]
pub unsafe fn invoke_list_registered_tests_closure(__f: *mut ListRegisteredTestsClosure, __args: *mut FuzzTest) {
    __invoke_fuzz_test(__f, __args);
}

#[inline]
pub unsafe fn invoke_for_each_input_closure(
    ret: *mut Status,
    __f: *mut ForEachInputClosure,
    __args: basic_string_view<i8, CharTraitsI8>,
    __args_3: optional<i32>,
    __args_4: *mut basic_string<i8>,
) {
    __invoke_string_view_for_each_input_closure(ret, __f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_run_command_closure(__f: *mut RunCommandClosure) -> bool {
    __invoke_3::<RunCommandClosure, bool, 0>(__f)
}

#[inline]
pub unsafe fn invoke_fn(
    __f: *const AnyInvocable<Impl_2<CoreImplStringView>>,
    __args: basic_string_view<i8, CharTraitsI8>,
    __args_3: Span<basic_string<i8>>,
) {
    __invoke_string_view_fn(__f, __args, __args_3);
}

#[inline]
pub unsafe fn invoke_member___bind_front_t_ref(
    __f: *mut __bind_front_t<*mut FuzzTestFuzzerImpl>,
    __args: basic_string_view<i8, CharTraitsI8>,
    __args_3: optional<i32>,
    __args_4: *mut FuzzTestFuzzerImplInput,
) {
    __invoke_string_view_member(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_member_ref(
    __f: *mut rt::MemberFn,
    __args: *mut FuzzTestFuzzerImpl,
    __args_3: basic_string_view<i8, CharTraitsI8>,
    __args_4: optional<i32>,
    __args_5: *mut FuzzTestFuzzerImplInput,
) {
    __invoke_fuzz_test_fuzzer_impl(__f, __args, __args_3, __args_4, __args_5);
}

#[inline]
pub unsafe fn invoke_member(__f: *mut rt::MemberFn, __args: *mut RuntimeWatchdog) {
    __invoke_ptr::<RuntimeWatchdog>(__f, __args);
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

impl equal_to<DictionaryEntry<VectorWasmType>> {
    #[inline]
    pub unsafe fn call_u8(
        self,
        __x: *const DictionaryEntry<VectorWasmType>,
        __y: *const DictionaryEntry<VectorWasmType>,
    ) -> bool {
        eq_u8(__x, __y)
    }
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
        __t: *const Local<SharedArrayBuffer>,
        __u: *const Local<SharedArrayBuffer>,
    ) -> bool {
        Local::<SharedArrayBuffer>::eq::<SharedArrayBuffer>(__t, __u)
    }

    #[inline]
    pub unsafe fn call_heap_object(self, __t: Handle<HeapObject>, __u: Handle<HeapObject>) -> bool {
        eq(&DirectHandle::<HeapObject>::from_handle(__t), &DirectHandle::<HeapObject>::from_handle(__u))
    }

    #[inline]
    pub unsafe fn call_machine_representation(self, __t: MachineRepresentation, __u: MachineRepresentation) -> bool {
        __t == __u
    }

    #[inline]
    pub unsafe fn call_machine_type(self, __t: MachineType, __u: MachineType) -> bool { __t.op_eq(__u) }

    #[inline]
    pub unsafe fn call_try_abort_result(self, __t: TryAbortResult, __u: TryAbortResult) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_number_operation_hint(self, __t: NumberOperationHint, __u: NumberOperationHint) -> bool {
        __t == __u
    }

    #[inline]
    pub unsafe fn call_node_mutrtcvoid(self, __t: *mut Node, __u: *const *mut rt::c_void) -> bool { __t.is_null() }
}

impl less<CrashKeyId> {
    #[inline]
    pub unsafe fn call_crash_key_id(self, __x: CrashKeyId, __y: CrashKeyId) -> bool { (__x as i32) < __y as i32 }
}

impl less<MachineRepresentation> {
    #[inline]
    pub unsafe fn call_machine_representation(self, __x: MachineRepresentation, __y: MachineRepresentation) -> bool {
        (__x as u8) < __y as u8
    }
}

impl less<ShuffleKey> {
    #[inline]
    pub unsafe fn call_shuffle_key(self, __x: ShuffleKey, __y: ShuffleKey) -> bool { (__x as i32) < __y as i32 }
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

impl __perfect_forward_impl<*mut FuzzTestFuzzerImpl> {
    #[inline]
    pub unsafe fn call_with_args(
        this: *mut Self,
        __args: basic_string_view<i8, CharTraitsI8>,
        __args_2: optional<i32>,
        __args_3: *mut FuzzTestFuzzerImplInput,
    ) {
        rt::zeroed!(__bind_front_op).call_fuzz_test_fuzzer_impl(
            get_0_tuple_ref::<rt::MemberFn, *mut FuzzTestFuzzerImpl>(&raw mut (*this).__bound_args),
            *get_1_tuple_ref::<rt::MemberFn, *mut FuzzTestFuzzerImpl>(&raw mut (*this).__bound_args),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __perfect_forward_impl<*mut RuntimeWatchdog> {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        rt::zeroed!(__bind_front_op).call_runtime_watchdog(
            get_move::<rt::MemberFn, *mut RuntimeWatchdog>(&raw mut (*this).__bound_args),
            *get_move_1_3::<rt::MemberFn, *mut RuntimeWatchdog>(&raw mut (*this).__bound_args),
        );
    }
}
