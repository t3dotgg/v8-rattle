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

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
use crate::include::v8_value;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_callbacks::{CrashKeyId, CrashKeySize, GCCallbackFlags, GCType};
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::include::v8_platform::Task;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_wasm::{CompiledWasmModule, ModuleCachingInterface};
use crate::lib::type_traits;
use crate::lib::absl::base::fast_type_id::{FastTypeIdType, eq};
use crate::lib::absl::functional::any_invocable::AnyInvocable_2;
use crate::lib::absl::types::span::Span;
use crate::lib::functional::{
    EqualToU8, EqualToVoid, LessVoid, __bind_front_op, __bind_front_t, __hash_impl, __hash_impl_2, __is_null,
    __is_null_fn, __is_null_fn_2, __perfect_forward_impl, __policy, __policy_func, __policy_func_100,
    __policy_func_101, __policy_func_102, __policy_func_103, __policy_func_119, __policy_func_12, __policy_func_13,
    __policy_func_14, __policy_func_15, __policy_func_17, __policy_func_18, __policy_func_2, __policy_func_20,
    __policy_func_21, __policy_func_22, __policy_func_23, __policy_func_24, __policy_func_25, __policy_func_26,
    __policy_func_27, __policy_func_28, __policy_func_29, __policy_func_30, __policy_func_31, __policy_func_32,
    __policy_func_33, __policy_func_34, __policy_func_35, __policy_func_36, __policy_func_37, __policy_func_38,
    __policy_func_39, __policy_func_40, __policy_func_41, __policy_func_42, __policy_func_43, __policy_func_44,
    __policy_func_45, __policy_func_46, __policy_func_47, __policy_func_48, __policy_func_49, __policy_func_5,
    __policy_func_50, __policy_func_51, __policy_func_52, __policy_func_53, __policy_func_54, __policy_func_55,
    __policy_func_56, __policy_func_57, __policy_func_58, __policy_func_59, __policy_func_60, __policy_func_61,
    __policy_func_62, __policy_func_63, __policy_func_64, __policy_func_65, __policy_func_66, __policy_func_67,
    __policy_func_68, __policy_func_69, __policy_func_7, __policy_func_70, __policy_func_71, __policy_func_74,
    __policy_func_75, __policy_func_76, __policy_func_8, __policy_func_9, __policy_storage,
    __throw_bad_function_call_2, equal_to, function, function_11, function_17, function_18, function_2, function_28,
    function_3, function_31, function_4, function_6, greater, hash, less, plus,
};
use crate::lib::json::value::Value;
use crate::lib::map::MapValueString;
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::set::SetI32Allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleI32I32U8, TupleI32I32U8Allocator, TupleMemberPtr, TupleSimd128ArraySimd128, TupleStringBasicStringFlagsU16,
    TupleStringBasicStringFlagsU8, TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, tuple_1_3,
};
use crate::lib::type_traits::{
    __invoke_16, __invoke_2, __invoke_ptr, __invoke_r, __invoke_r_2, __invoke_r_3, __invoke_r_5, __invoke_r_6,
    __invoke_r_isolate, __invoke_r_move, __invoke_r_native_module, __invoke_r_ref, __invoke_r_ref_void,
    __invoke_r_ref_void_2, __invoke_r_void, __invoke_r_void_2, __invoke_r_void_5, false_type,
};
use crate::lib::typeinfo::type_info;
use crate::lib::utility::pair;
use crate::lib::variant::{VariantNumType, VariantWasmModuleObject};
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
use crate::src::base::template_meta_programming::list::List1GraphEmitter;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::external_reference;
use crate::src::codegen::code_stub_assembler::{LogicalAndClosure, LogicalOrClosure};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{BoolT, TNode};
use crate::src::common::globals::InlineCacheState;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{StoreRepresentation, eq_store_representation};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObserverObservation, ObservableNodeState};
use crate::src::compiler::simplified_operator::{FieldAccess, NumberOperationHint, eq_field_access};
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
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::heap::local_heap::{ExecuteMainThreadWhileParkedClosure, ExecuteWhileParkedClosure};
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::script::ScriptType;
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::torque::ls::json::JsonValue;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{CanonicalTypeIndex, Nullability, ValueType};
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
use crate::test_::unittests::compiler::node_test_utils;
use crate::test_::unittests::compiler::calls_with_arraylike_or_spread_unittest::{
    CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure,
    CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure_2,
};
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterStateKey;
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
use crate::test_::unittests::copies::lib::tuple::{
    TupleI32Set, TupleI32VectorI32, TupleModule, TupleModuleGraphSpec, TupleStringBasicStringI8,
    TupleStringBasicStringString, TupleWasmOpcode, get_member_0, get_member_1, get_mut_fuzz_test_fuzzer_impl_0,
    get_mut_fuzz_test_fuzzer_impl_1,
};
use crate::test_::unittests::copies::lib::type_traits::{
    __invoke_execute_main_thread_while_parked_closure, __invoke_execute_while_parked_closure,
    __invoke_fast_type_id_type, __invoke_fuzz_test, __invoke_fuzz_test_fuzzer_impl, __invoke_r_i32, __invoke_r_isize,
    __invoke_string_view_fn, __invoke_string_view_for_each_input_closure, __invoke_string_view_member,
};
use crate::test_::unittests::copies::lib::utility::eq_use_counter_feature;
use crate::test_::unittests::copies::src::codegen::code_stub_assembler::{
    LogicalAnyClosure, LogicalAnyClosureBoolT, LogicalAnyClosureTestBodyClosure,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerMachineLoweringReducer;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::eq_u8;
use crate::test_::unittests::execution::microtask_queue_unittest::{
    MicrotaskQueueTestBufferGrowthTestTestBodyClosure, MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2,
    MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3, MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure,
    MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure, MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure,
    MicrotaskQueueTestVisitRootTestTestBodyClosure, MicrotaskQueueTestVisitRootTestTestBodyClosure_2,
};
use crate::test_::unittests::heap::concurrent_allocation_unittest::ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure;
use crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::{
    CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure,
    CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure,
    CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure,
};
use crate::test_::unittests::heap::global_handles_unittest::{
    GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure, GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2,
};
use crate::test_::unittests::heap::heap_unittest::{
    TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure,
    TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure,
};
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
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    Closure, FuzzBinopOp, FuzzExtMulPairwiseTree,
};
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
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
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
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::BuildEntireDFAClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::fuzztest::src::fuzztest::internal::googletest_adaptor::GTestTestAdaptorTestBodyClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    ForEachInputClosure, FuzzTest, FuzzTestFuzzerImpl, FuzzTestFuzzerImplInput, RuntimeWatchdog,
};
use crate::third_party::fuzztest::src::fuzztest::internal::subprocess::RunCommandClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    ActionIgnoreArgsSharedArrayBuffer, ActionIgnoreArgsU32, OnceActionIgnoreIncomingArguments,
    OnceActionIgnoreIncomingArgumentsU32, OnceImpl, ReturnActionImpl, StdFunctionAdaptor,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{ActionAdaptor, ActionAdaptor_2};

impl __bind_front_op {
    #[inline]
    pub unsafe fn call_fuzz_test_fuzzer_impl(
        self,
        __args: *mut rt::MemberFn,
        __args_2: *mut FuzzTestFuzzerImpl,
        __args_3: string_view,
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

pub static CREATE_POLICY_U32_ONCE_IMPL: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_u32_once_impl),
    __destroy: Some(__policy::__large_destroy_c_u32_once_impl),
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

pub static CREATE_POLICY_USIZE_ONCE_IMPL: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_usize_once_impl),
    __destroy: Some(__policy::__large_destroy_c_usize_once_impl),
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

pub static CREATE_POLICY_U32_IMPL: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_u32_impl),
    __destroy: Some(__policy::__large_destroy_c_u32_impl),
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
            ReduceNewArrayClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_double_array_min_max_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<
            ReduceDoubleArrayMinMaxClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_create_substring_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<
            MachineLoweringReducerCreateSubstringClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_create_substring_closure_4(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<
            MachineLoweringReducerCreateSubstringClosure_2<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_string_locale_compare_intl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<
            ReduceStringLocaleCompareIntlClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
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
        Self::__large_clone_test_body_closure::<
            CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_9(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_test_body_closure::<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>(
            p0,
        )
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
        Self::__large_clone::<BuildEntireDFAClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_u32_impl(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ActionIgnoreArgsU32>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_shared_array_buffer(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ActionIgnoreArgsSharedArrayBuffer>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_3(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_4(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_usize_once_impl(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<StdFunctionAdaptor<OnceImpl<i32, usize>>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_5(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_6(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_7(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_8(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_u32_once_impl(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_9(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_10(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_11(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_12(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_13(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduction(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>>(
            p0,
        )
    }

    pub unsafe extern "C" fn __large_clone_c_test_body_closure_std_function_adaptor_14(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_2::<StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_usize_impl(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ReturnActionImpl<i32, usize>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ActionAdaptor<function_3<*mut Isolate>>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ActionAdaptor<function_2<usize>>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_3(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ActionAdaptor<function_17>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_4(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ActionAdaptor<function_18>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_5(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ActionAdaptor<function_3<*mut Isolate, MaybeLocal<Object>>>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_6(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ActionAdaptor_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_7(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ActionAdaptor<function_3<*mut Node, Reduction>>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_action_adaptor_8(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ActionAdaptor<function_6>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_logical_any_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<LogicalAnyClosureTestBodyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_logical_any_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<LogicalAnyClosureBoolT>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_new_array_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            ReduceNewArrayClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_double_array_min_max_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            ReduceDoubleArrayMinMaxClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_create_substring_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            MachineLoweringReducerCreateSubstringClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_create_substring_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            MachineLoweringReducerCreateSubstringClosure_2<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_string_locale_compare_intl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            ReduceStringLocaleCompareIntlClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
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
        Self::__large_destroy::<BuildEntireDFAClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_u32_impl(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<ActionIgnoreArgsU32>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_shared_array_buffer(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<ActionIgnoreArgsSharedArrayBuffer>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            StdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_2(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_3(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_4(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_usize_once_impl(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<StdFunctionAdaptor<OnceImpl<i32, usize>>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_5(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_6(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_7(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_8(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_u32_once_impl(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_9(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_10(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_11(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_12(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure>,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_13(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduction(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>>(
            p0,
        )
    }

    pub unsafe extern "C" fn __large_destroy_c_test_body_closure_std_function_adaptor_14(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_usize_impl(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<ReturnActionImpl<i32, usize>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<ActionAdaptor<function_3<*mut Isolate>>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_2(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<ActionAdaptor<function_2<usize>>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_3(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<ActionAdaptor<function_17>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_4(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<ActionAdaptor<function_18>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_5(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<ActionAdaptor<function_3<*mut Isolate, MaybeLocal<Object>>>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_6(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<ActionAdaptor_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_7(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<ActionAdaptor<function_3<*mut Node, Reduction>>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_action_adaptor_8(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<ActionAdaptor<function_6>>(p0)
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Isolate) -> bool> {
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
        __invoke_r_2::<
            *mut ValueSerializerTestWithHostObjectClosure,
            *mut Isolate,
            bool,
            ValueSerializerTestWithHostObjectClosure,
            *mut Isolate,
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor_isolate(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> bool {
        let func = *(*__buf).__large()
            as *mut StdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
            >;
        __invoke_r_2::<
            StdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
            >,
            *mut Isolate,
            bool,
            StdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
            >,
            *mut Isolate,
            0,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor_isolate_2(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> bool {
        let func = *(*__buf).__large()
            as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>;
        __invoke_r_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>,
            *mut Isolate,
            bool,
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>,
            *mut Isolate,
            0,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor_isolate_3(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> bool {
        let func = *(*__buf).__large()
            as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>;
        __invoke_r_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>,
            *mut Isolate,
            bool,
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>,
            *mut Isolate,
            0,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor_isolate_4(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> bool {
        let func = *(*__buf).__large()
            as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>;
        __invoke_r_2::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>,
            *mut Isolate,
            bool,
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>,
            *mut Isolate,
            0,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_action_adaptor_isolate(__buf: *const __policy_storage, __args: *mut Isolate) -> bool {
        let func = *(*__buf).__large() as *mut ActionAdaptor<function_3<*mut Isolate>>;
        __invoke_r_2::<
            ActionAdaptor<function_3<*mut Isolate>>,
            *mut Isolate,
            bool,
            ActionAdaptor<function_3<*mut Isolate>>,
            *mut Isolate,
            0,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn new_5() -> Self {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        __f: *mut StdFunctionAdaptor<
            ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const StdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_std_function_adaptor_isolate);
        (*this).__policy = __policy::__create::<
            StdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
            >,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure>, StdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure>::new_move(__f));
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure>>()) as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure>, StdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure>::new_move(__f)) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_2(
        this: *mut Self,
        __f: *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_std_function_adaptor_isolate_2);
        (*this).__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>, StdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>::new_move(__f));
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>>()) as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>, StdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>::new_move(__f)) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_3(
        this: *mut Self,
        __f: *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_std_function_adaptor_isolate_3);
        (*this).__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>, StdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>::new_move(__f));
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>>()) as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>, StdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>::new_move(__f)) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_4(
        this: *mut Self,
        __f: *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_std_function_adaptor_isolate_4);
        (*this).__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>, StdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>::new_move(__f));
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>>()) as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>, StdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>::new_move(__f)) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor(this: *mut Self, __f: *mut ActionAdaptor<function_3<*mut Isolate>>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ActionAdaptor<function_3<*mut Isolate>>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_action_adaptor_isolate);
        (*this).__policy = __policy::__create::<ActionAdaptor<function_3<*mut Isolate>>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ActionAdaptor<function_3<*mut Isolate>>,
                ActionAdaptor::<function_3<*mut Isolate>>::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ActionAdaptor<function_3<*mut Isolate>>>())
                    as *mut ActionAdaptor<function_3<*mut Isolate>>,
                ActionAdaptor::<function_3<*mut Isolate>>::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_6(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_4(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_16(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_12 {
    #[inline]
    pub unsafe fn __empty_func_2(ret: *mut vector<Value, allocator<Value>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_10() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_2),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_22(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_5(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_48(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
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

impl __policy_func<unsafe fn(*mut VectorBool, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_3(ret: *mut VectorBool, p1: *const __policy_storage) { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn new_11() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_3),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_23(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_6(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_49(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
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

impl __policy_func_13 {
    #[inline]
    pub unsafe fn __empty_func_4(ret: *mut vector<i8, allocator<i8>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_12() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_4),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_24(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_7(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_50(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_4(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_14 {
    #[inline]
    pub unsafe fn __empty_func_5(ret: *mut vector<f64, allocator<f64>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_13() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_5),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_25(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_8(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_51(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_5(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_15 {
    #[inline]
    pub unsafe fn __empty_func_6(ret: *mut vector<i32, allocator<i32>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn __empty_func_72(ret: *mut vector<i32, allocator<i32>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_14() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_6),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_80() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_72),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_26(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_copy_92(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_9(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_76(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_52(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn destroy_119(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_6(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn assign_72(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorI32Array, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_7(ret: *mut VectorI32Array, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_15() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_7),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_27(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_11(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_54(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_7(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorU8Array16, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_8(ret: *mut VectorU8Array16, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_16() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_8),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_28(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_12(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_55(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_8(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorSimd128_2, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_9(ret: *mut VectorSimd128_2, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_17() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_9),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_29(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_13(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_56(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_9(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorSimd128_3, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_10(ret: *mut VectorSimd128_3, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_18() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_10),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_30(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_14(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_57(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_10(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorSimd128_4, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_11(ret: *mut VectorSimd128_4, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_19() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_11),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_31(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_15(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_58(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_11(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_17 {
    #[inline]
    pub unsafe fn __empty_func_12(
        ret: *mut vector<MapValueString, allocator<MapValueString>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_20() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_12),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_32(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_16(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_59(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_12(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorStringPairValue, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_13(ret: *mut VectorStringPairValue, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_21() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_13),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_33(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_17(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_60(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_13(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_18 {
    #[inline]
    pub unsafe fn __empty_func_14(
        ret: *mut vector<SetI32Allocator, allocator<SetI32Allocator>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_22() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_14),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_34(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_18(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_61(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_14(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_20 {
    #[inline]
    pub unsafe fn __empty_func_16(
        ret: *mut vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_24() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_16),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_36(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_20(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_63(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_16(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_21 {
    #[inline]
    pub unsafe fn __empty_func_17(
        ret: *mut vector<TupleI32I32U8, allocator<TupleI32I32U8>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_25() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_17),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_37(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_21(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_64(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_17(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_22 {
    #[inline]
    pub unsafe fn __empty_func_18(ret: *mut vector<tuple_1_3, allocator<tuple_1_3>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_26() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_18),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_38(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_22(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_65(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_18(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_23 {
    #[inline]
    pub unsafe fn __empty_func_19(
        ret: *mut vector<TupleSimd128ArraySimd128, allocator<TupleSimd128ArraySimd128>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_27() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_19),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_39(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_23(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_66(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_19(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_24 {
    #[inline]
    pub unsafe fn __empty_func_20(ret: *mut vector<TupleI32Set, allocator<TupleI32Set>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_28() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_20),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_40(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_24(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_67(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_20(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_25 {
    #[inline]
    pub unsafe fn __empty_func_21(
        ret: *mut vector<TupleStringBasicStringString, allocator<TupleStringBasicStringString>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_29() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_21),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_41(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_25(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_68(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_21(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_26 {
    #[inline]
    pub unsafe fn __empty_func_22(
        ret: *mut vector<TupleStringBasicStringFlagsU8, allocator<TupleStringBasicStringFlagsU8>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_30() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_22),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_42(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_26(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_69(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_22(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_27 {
    #[inline]
    pub unsafe fn __empty_func_23(
        ret: *mut vector<TupleStringBasicStringFlagsU16, allocator<TupleStringBasicStringFlagsU16>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_31() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_23),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_43(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_27(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_70(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_23(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_28 {
    #[inline]
    pub unsafe fn __empty_func_24(
        ret: *mut vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_32() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_24),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_44(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_28(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_71(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_24(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_29 {
    #[inline]
    pub unsafe fn __empty_func_25(
        ret: *mut vector<TupleI32VectorI32, allocator<TupleI32VectorI32>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_33() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_25),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_45(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_29(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_72(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_25(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_30 {
    #[inline]
    pub unsafe fn __empty_func_26(ret: *mut vector<TupleModule, allocator<TupleModule>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_34() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_26),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_46(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_30(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_73(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_26(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_31 {
    #[inline]
    pub unsafe fn __empty_func_27(
        ret: *mut vector<TupleModuleGraphSpec, allocator<TupleModuleGraphSpec>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_35() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_27),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_47(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_31(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_74(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_27(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_32 {
    #[inline]
    pub unsafe fn __empty_func_28(
        ret: *mut vector<TupleWasmOpcodeBoolSimd128, allocator<TupleWasmOpcodeBoolSimd128>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_36() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_28),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_48(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_32(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_75(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_28(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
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
    pub unsafe fn __empty_func_29(ret: *mut VectorWasmOpcode, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_37() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_29),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_49(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_33(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_76(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_29(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_33 {
    #[inline]
    pub unsafe fn __empty_func_30(
        ret: *mut vector<TupleWasmOpcode, allocator<TupleWasmOpcode>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_38() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_30),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_50(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_34(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_77(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_30(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_34 {
    #[inline]
    pub unsafe fn __empty_func_31(
        ret: *mut vector<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_39() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_31),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_51(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_35(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_78(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_31(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_35 {
    #[inline]
    pub unsafe fn __empty_func_32(
        ret: *mut vector<TupleWasmOpcodeSimd128Simd128, allocator<TupleWasmOpcodeSimd128Simd128>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_40() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_32),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_52(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_36(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_79(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_32(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_36 {
    #[inline]
    pub unsafe fn __empty_func_33(
        ret: *mut vector<TupleWasmOpcodeWasmOpcodeSimd128, allocator<TupleWasmOpcodeWasmOpcodeSimd128>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_41() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_33),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_53(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_37(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_80(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_33(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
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
    pub unsafe fn __empty_func_34(ret: *mut VectorGenericKind, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_42() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_34),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_54(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_38(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_81(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_34(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorFunctionType, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_35(ret: *mut VectorFunctionType, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_43() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_35),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_55(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_39(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_82(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_35(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_37 {
    #[inline]
    pub unsafe fn __empty_func_36(
        ret: *mut vector<VariantNumType, allocator<VariantNumType>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_44() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_36),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_56(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_40(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_83(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_36(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorValueVector, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_37(ret: *mut VectorValueVector, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_45() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_37),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_57(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_41(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_84(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_37(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorI32Vector, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_38(ret: *mut VectorI32Vector, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_46() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_38),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_58(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_42(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_85(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_38(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorU8Vector, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_39(ret: *mut VectorU8Vector, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_47() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_39),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_59(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_43(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_86(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_39(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorU16Vector, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_40(ret: *mut VectorU16Vector, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_48() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_40),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_60(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_44(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_87(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_40(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorDriverActionSpec, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_41(ret: *mut VectorDriverActionSpec, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_49() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_41),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_61(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_45(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_88(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_41(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorEdgeSpec, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_42(ret: *mut VectorEdgeSpec, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_50() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_42),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_62(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_46(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_89(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_42(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorSourceModuleSpec, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_43(ret: *mut VectorSourceModuleSpec, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_51() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_43),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_63(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_47(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_90(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_43(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorStmtSpec, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_44(ret: *mut VectorStmtSpec, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_52() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_44),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_64(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_48(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_91(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_44(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorSyntheticModuleKind, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_45(ret: *mut VectorSyntheticModuleKind, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_53() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_45),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_65(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_49(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_92(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_45(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorFuzzBinopOp, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_46(ret: *mut VectorFuzzBinopOp, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_54() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_46),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_66(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_50(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_93(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_46(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorFieldType, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_47(ret: *mut VectorFieldType, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_55() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_47),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_67(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_51(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_94(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_47(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorModuleVector, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_48(ret: *mut VectorModuleVector, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_56() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_48),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_68(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_52(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_95(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_48(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorRecursionGroup, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_49(ret: *mut VectorRecursionGroup, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_57() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_49),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_69(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_53(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_96(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_49(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorSubType, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_50(ret: *mut VectorSubType, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_58() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_50),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_70(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_54(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_97(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_50(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut VectorValType, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_51(ret: *mut VectorValType, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_59() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_51),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_71(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_55(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_98(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_51(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_38 {
    #[inline]
    pub unsafe fn __empty_func_52(ret: *mut vector<u8, allocator<u8>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_60() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_52),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_72(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_56(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_99(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_52(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_39 {
    #[inline]
    pub unsafe fn __empty_func_53(ret: *mut vector<u32, allocator<u32>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn __empty_func_75(ret: *mut vector<u32, allocator<u32>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn __empty_func_78(ret: *mut vector<u32, allocator<u32>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_61() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_53),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_83() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_75),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_86() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_78),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_73(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_copy_95(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_copy_98(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_57(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_79(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_82(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_100(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn destroy_122(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn destroy_125(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_53(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn assign_75(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn assign_78(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_40 {
    #[inline]
    pub unsafe fn __empty_func_54(ret: *mut vector<u16, allocator<u16>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_62() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_54),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_74(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_58(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_101(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_54(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_41 {
    #[inline]
    pub unsafe fn __empty_func_55(
        ret: *mut vector<DefaultExportKind, allocator<DefaultExportKind>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_63() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_55),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_75(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_59(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_102(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_55(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_42 {
    #[inline]
    pub unsafe fn __empty_func_56(
        ret: *mut vector<DriverActionKind, allocator<DriverActionKind>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_64() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_56),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_76(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_60(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_103(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_56(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_43 {
    #[inline]
    pub unsafe fn __empty_func_57(
        ret: *mut vector<DriverActionSpec, allocator<DriverActionSpec>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_65() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_57),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_77(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_61(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_104(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_57(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_44 {
    #[inline]
    pub unsafe fn __empty_func_58(ret: *mut vector<EdgeKind, allocator<EdgeKind>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_66() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_58),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_78(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_62(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_105(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_58(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_45 {
    #[inline]
    pub unsafe fn __empty_func_59(ret: *mut vector<EdgeSpec, allocator<EdgeSpec>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_67() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_59),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_79(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_63(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_106(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_59(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_46 {
    #[inline]
    pub unsafe fn __empty_func_60(
        ret: *mut vector<ModuleGraphSpec, allocator<ModuleGraphSpec>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_68() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_60),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_80(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_64(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_107(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_60(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_47 {
    #[inline]
    pub unsafe fn __empty_func_61(ret: *mut vector<OpKind, allocator<OpKind>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_69() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_61),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_81(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_65(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_108(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_61(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_48 {
    #[inline]
    pub unsafe fn __empty_func_62(
        ret: *mut vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_70() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_62),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_82(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_66(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_109(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_62(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_49 {
    #[inline]
    pub unsafe fn __empty_func_63(ret: *mut vector<StmtSpec, allocator<StmtSpec>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_71() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_63),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_83(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_67(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_110(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_63(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_50 {
    #[inline]
    pub unsafe fn __empty_func_64(
        ret: *mut vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_72() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_64),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_84(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_68(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_111(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_64(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_51 {
    #[inline]
    pub unsafe fn __empty_func_65(
        ret: *mut vector<ThenExportSpec, allocator<ThenExportSpec>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_73() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_65),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_85(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_69(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_112(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_65(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_52 {
    #[inline]
    pub unsafe fn __empty_func_66(
        ret: *mut vector<ThenSettleKind, allocator<ThenSettleKind>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_74() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_66),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_86(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_70(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_113(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_66(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_53 {
    #[inline]
    pub unsafe fn __empty_func_67(ret: *mut vector<WrapperKind, allocator<WrapperKind>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_75() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_67),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_87(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_71(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_114(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_67(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_54 {
    #[inline]
    pub unsafe fn __empty_func_68(
        ret: *mut vector<Flags<i32, i32, i32>, allocator<Flags<i32, i32, i32>>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_76() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_68),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_88(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_72(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_115(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_68(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_55 {
    #[inline]
    pub unsafe fn __empty_func_69(ret: *mut vector<SharedFlag, allocator<SharedFlag>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_77() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_69),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_89(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_73(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_116(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_69(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_56 {
    #[inline]
    pub unsafe fn __empty_func_70(ret: *mut vector<Float32, allocator<Float32>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_78() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_70),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_90(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_74(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_117(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_70(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_57 {
    #[inline]
    pub unsafe fn __empty_func_71(ret: *mut vector<Simd128, allocator<Simd128>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_79() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_71),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_91(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_75(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_118(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_71(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_58 {
    #[inline]
    pub unsafe fn __empty_func_73(ret: *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_81() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_73),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_93(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_77(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_120(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_73(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_59 {
    #[inline]
    pub unsafe fn __empty_func_74(
        ret: *mut vector<FuzzExtMulPairwiseTree, allocator<FuzzExtMulPairwiseTree>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_82() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_74),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_94(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_78(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_121(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_74(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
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
    pub unsafe fn __empty_func_76(ret: *mut vector<Nullability, allocator<Nullability>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_84() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_76),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_96(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_80(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_123(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_76(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_61 {
    #[inline]
    pub unsafe fn __empty_func_77(ret: *mut vector<ValueType, allocator<ValueType>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_85() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_77),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_97(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_81(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_124(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_77(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_62 {
    #[inline]
    pub unsafe fn __empty_func_79(ret: *mut vector<ArrayType, allocator<ArrayType>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_87() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_79),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_99(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_83(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_126(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_79(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_63 {
    #[inline]
    pub unsafe fn __empty_func_80(ret: *mut vector<FieldType, allocator<FieldType>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_88() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_80),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_100(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_84(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_127(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_80(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_64 {
    #[inline]
    pub unsafe fn __empty_func_81(
        ret: *mut vector<FunctionType, allocator<FunctionType>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_89() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_81),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_101(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_85(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_128(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_81(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_65 {
    #[inline]
    pub unsafe fn __empty_func_82(ret: *mut vector<Module, allocator<Module>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_90() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_82),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_102(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_86(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_129(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_82(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_66 {
    #[inline]
    pub unsafe fn __empty_func_83(ret: *mut vector<NumType, allocator<NumType>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_91() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_83),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_103(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_87(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_130(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_83(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_67 {
    #[inline]
    pub unsafe fn __empty_func_84(
        ret: *mut vector<RecursionGroup, allocator<RecursionGroup>>,
        p1: *const __policy_storage,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_92() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_84),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_104(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_88(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_131(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_84(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_68 {
    #[inline]
    pub unsafe fn __empty_func_85(ret: *mut vector<RefType, allocator<RefType>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_93() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_85),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_105(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_89(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_132(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_85(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_69 {
    #[inline]
    pub unsafe fn __empty_func_86(ret: *mut vector<StructType, allocator<StructType>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_94() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_86),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_106(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_90(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_133(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_86(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_70 {
    #[inline]
    pub unsafe fn __empty_func_87(ret: *mut vector<SubType, allocator<SubType>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_95() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_87),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_107(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_91(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_134(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_87(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_71 {
    #[inline]
    pub unsafe fn __empty_func_88(ret: *mut vector<ValType, allocator<ValType>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_96() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_88),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_108(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_92(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_135(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_88(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_74 {
    #[inline]
    pub unsafe fn __empty_func_isolate_object(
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
        Self::__call_func_4::<*mut Isolate, Local<Object>, Maybe<bool>, ValueSerializerTestWithHostObjectClosure_2>(
            p0, p1, *p2,
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_isolate(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>,
        >(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor_2(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_isolate::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>,
        >(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor_3(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_isolate::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3>,
        >(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_std_function_adaptor_4(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_isolate::<
            StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2>,
        >(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_action_adaptor_object(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<Object>,
    ) -> Maybe<bool> {
        Self::__call_func_isolate::<ActionAdaptor<function_17>>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn new_99() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_isolate_object),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_value_serializer_test_with_host_object_closure_2(
        this: *mut Self,
        __f: *mut ValueSerializerTestWithHostObjectClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ValueSerializerTestWithHostObjectClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_value_serializer_test_with_host_object_closure);
        (*this).__policy = __policy::__create::<ValueSerializerTestWithHostObjectClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_9(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_10(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_11(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_12(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_13(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_14(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_15(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_16(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_5(
        this: *mut Self,
        __f: *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor);
        (*this).__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>, StdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>::new_move(__f));
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>>()) as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>, StdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>::new_move(__f)) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_6(
        this: *mut Self,
        __f: *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor_2);
        (*this).__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>, StdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>::new_move(__f));
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>>()) as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>, StdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>::new_move(__f)) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_7(
        this: *mut Self,
        __f: *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3>,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor_3);
        (*this).__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3>,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3>, StdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3>::new_move(__f));
        } else {
            *(*this).__buf.__large() =
                rt::new_at(
                    rt::operator_new(size_of::<
                        StdFunctionAdaptor<
                            ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
                        >,
                    >())
                        as *mut StdFunctionAdaptor<
                            ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
                        >,
                    StdFunctionAdaptor::<
                        ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
                    >::new_move(__f),
                ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_8(
        this: *mut Self,
        __f: *mut StdFunctionAdaptor<
            ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const StdFunctionAdaptor<
                ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_std_function_adaptor_4);
        (*this).__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2>,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut StdFunctionAdaptor<
                        ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
                    >,
                StdFunctionAdaptor::<
                    ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
                >::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    StdFunctionAdaptor<
                        ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
                    >,
                >())
                    as *mut StdFunctionAdaptor<
                        ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
                    >,
                StdFunctionAdaptor::<
                    ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
                >::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor_3(this: *mut Self, __f: *mut ActionAdaptor<function_17>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ActionAdaptor<function_17>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_action_adaptor_object);
        (*this).__policy = __policy::__create::<ActionAdaptor<function_17>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ActionAdaptor<function_17>,
                ActionAdaptor::<function_17>::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ActionAdaptor<function_17>>()) as *mut ActionAdaptor<function_17>,
                ActionAdaptor::<function_17>::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_111(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_94(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_155(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_75 {
    #[inline]
    pub unsafe fn __empty_func_isolate_shared_array_buffer(
        p1: *const __policy_storage,
        p2: *mut Isolate,
        p3: *mut Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn __call_func_u32_impl(
        __buf: *const __policy_storage,
        mut __args: *mut Isolate,
        __args_2: *mut Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        let func = *(*__buf).__large() as *mut ActionIgnoreArgsU32;
        __invoke_r_isolate::<Maybe<u32>, Maybe<u32>, Local<SharedArrayBuffer>>(func, &raw mut __args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_func_u32_once_impl(
        __buf: *const __policy_storage,
        mut __args: *mut Isolate,
        __args_2: *mut Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        let func = *(*__buf).__large() as *mut StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>;
        __invoke_r_move::<
            StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>,
            *mut *mut Isolate,
            *mut Local<SharedArrayBuffer>,
            Maybe<u32>,
            *mut Isolate,
            Local<SharedArrayBuffer>,
        >(*func, &raw mut __args, __args_2)
    }

    pub unsafe fn __call_func_plain_action_adaptor_shared_array_buffer(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *mut Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        Self::__call_func_isolate::<ActionAdaptor<function_18>>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn new_100() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_isolate_shared_array_buffer),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_u32_impl(this: *mut Self, __f: *mut ActionIgnoreArgsU32) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ActionIgnoreArgsU32>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_u32_impl);
        (*this).__policy = __policy::__create::<ActionIgnoreArgsU32>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ActionIgnoreArgsU32, ActionIgnoreArgsU32::new_move(*__f));
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ActionIgnoreArgsU32>()) as *mut ActionIgnoreArgsU32,
                ActionIgnoreArgsU32::new_move(*__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_u32_once_impl(
        this: *mut Self,
        __f: *mut StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_u32_once_impl);
        (*this).__policy = __policy::__create::<StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>,
                StdFunctionAdaptor::<OnceActionIgnoreIncomingArgumentsU32>::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>>())
                    as *mut StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>,
                StdFunctionAdaptor::<OnceActionIgnoreIncomingArgumentsU32>::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor_4(this: *mut Self, __f: *mut ActionAdaptor<function_18>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ActionAdaptor<function_18>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_action_adaptor_shared_array_buffer);
        (*this).__policy = __policy::__create::<ActionAdaptor<function_18>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ActionAdaptor<function_18>,
                ActionAdaptor::<function_18>::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ActionAdaptor<function_18>>()) as *mut ActionAdaptor<function_18>,
                ActionAdaptor::<function_18>::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_112(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_95(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_156(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Isolate) -> MaybeLocal<Object>> {
    #[inline]
    pub unsafe fn __empty_func_isolate_2(p1: *const __policy_storage, p2: *mut Isolate) -> MaybeLocal<Object> {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_isolate(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> MaybeLocal<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure;
        __invoke_r_3::<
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
        __invoke_r_3::<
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
        __invoke_r_3::<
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
        __invoke_r_3::<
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
        __invoke_r_3::<
            *mut ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure,
            *mut Isolate,
            MaybeLocal<Object>,
            Local<Object>,
            Object,
            ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor_isolate_5(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> MaybeLocal<Object> {
        let func = *(*__buf).__large()
            as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>;
        __invoke_r_3::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>,
            *mut Isolate,
            MaybeLocal<Object>,
            Local<Object>,
            Object,
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor_isolate_6(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> MaybeLocal<Object> {
        let func = *(*__buf).__large()
            as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>;
        __invoke_r_3::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>,
            *mut Isolate,
            MaybeLocal<Object>,
            Local<Object>,
            Object,
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor_isolate_7(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> MaybeLocal<Object> {
        let func = *(*__buf).__large()
            as *mut StdFunctionAdaptor<
                ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
            >;
        __invoke_r_3::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2>,
            *mut Isolate,
            MaybeLocal<Object>,
            Local<Object>,
            Object,
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2>,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor_isolate_8(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> MaybeLocal<Object> {
        let func = *(*__buf).__large()
            as *mut StdFunctionAdaptor<
                ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
            >;
        __invoke_r_3::<
            StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure>,
            *mut Isolate,
            MaybeLocal<Object>,
            Local<Object>,
            Object,
            StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure>,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_action_adaptor_isolate_2(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
    ) -> MaybeLocal<Object> {
        let func = *(*__buf).__large() as *mut ActionAdaptor<function_3<*mut Isolate, MaybeLocal<Object>>>;
        __invoke_r_2::<
            ActionAdaptor<function_3<*mut Isolate, MaybeLocal<Object>>>,
            *mut Isolate,
            MaybeLocal<Object>,
            ActionAdaptor<function_3<*mut Isolate, MaybeLocal<Object>>>,
            *mut Isolate,
            0,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn new_101() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_isolate_2),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_17(
        this: *mut Self,
        __f: *mut ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_isolate);
        (*this).__policy = __policy::__create::<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_18(
        this: *mut Self,
        __f: *mut ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_isolate_2);
        (*this).__policy = __policy::__create::<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_19(
        this: *mut Self,
        __f: *mut ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_isolate_3);
        (*this).__policy = __policy::__create::<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_20(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_21(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_9(
        this: *mut Self,
        __f: *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_std_function_adaptor_isolate_5);
        (*this).__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>,
                StdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>::new_move(
                    __f,
                ),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>,
                >())
                    as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>,
                StdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>::new_move(
                    __f,
                ),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_10(
        this: *mut Self,
        __f: *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_std_function_adaptor_isolate_6);
        (*this).__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>, StdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>::new_move(__f));
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>>()) as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>, StdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>::new_move(__f)) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_11(
        this: *mut Self,
        __f: *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2>,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_std_function_adaptor_isolate_7);
        (*this).__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2>,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2>, StdFunctionAdaptor::<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2>::new_move(__f));
        } else {
            *(*this).__buf.__large() =
                rt::new_at(
                    rt::operator_new(size_of::<
                        StdFunctionAdaptor<
                            ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
                        >,
                    >())
                        as *mut StdFunctionAdaptor<
                            ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
                        >,
                    StdFunctionAdaptor::<
                        ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
                    >::new_move(__f),
                ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_12(
        this: *mut Self,
        __f: *mut StdFunctionAdaptor<
            ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const StdFunctionAdaptor<
                ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_std_function_adaptor_isolate_8);
        (*this).__policy = __policy::__create::<
            StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure>,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut StdFunctionAdaptor<
                        ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
                    >,
                StdFunctionAdaptor::<
                    ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
                >::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    StdFunctionAdaptor<
                        ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
                    >,
                >())
                    as *mut StdFunctionAdaptor<
                        ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
                    >,
                StdFunctionAdaptor::<
                    ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
                >::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor_5(
        this: *mut Self,
        __f: *mut ActionAdaptor<function_3<*mut Isolate, MaybeLocal<Object>>>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ActionAdaptor<function_3<*mut Isolate, MaybeLocal<Object>>>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_action_adaptor_isolate_2);
        (*this).__policy = __policy::__create::<ActionAdaptor<function_3<*mut Isolate, MaybeLocal<Object>>>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ActionAdaptor<function_3<*mut Isolate, MaybeLocal<Object>>>,
                ActionAdaptor::<function_3<*mut Isolate, MaybeLocal<Object>>>::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ActionAdaptor<function_3<*mut Isolate, MaybeLocal<Object>>>>())
                    as *mut ActionAdaptor<function_3<*mut Isolate, MaybeLocal<Object>>>,
                ActionAdaptor::<function_3<*mut Isolate, MaybeLocal<Object>>>::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_113(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_96(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_157(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_76 {
    #[inline]
    pub unsafe fn __empty_func_isolate_u32(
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
        mut __args_2: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        let func = *(*__buf).__large() as *mut ActionIgnoreArgsSharedArrayBuffer;
        __invoke_r_isolate::<Local<SharedArrayBuffer>, MaybeLocal<SharedArrayBuffer>, u32>(
            func,
            &raw mut __args,
            &raw mut __args_2,
        )
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor_isolate_u32(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_2: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        let func = *(*__buf).__large() as *mut StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>;
        __invoke_r_move::<StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>, *mut Isolate, u32, MaybeLocal<SharedArrayBuffer>, *mut Isolate, u32>(*func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_func_action_adaptor_isolate_u32(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_2: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        let func = *(*__buf).__large() as *mut ActionAdaptor_2;
        __invoke_r_move::<ActionAdaptor_2, *mut Isolate, u32, MaybeLocal<SharedArrayBuffer>, *mut Isolate, u32>(
            *func, __args, __args_2,
        )
    }

    #[inline]
    pub unsafe fn new_102() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_isolate_u32),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_shared_array_buffer(this: *mut Self, __f: *mut ActionIgnoreArgsSharedArrayBuffer) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ActionIgnoreArgsSharedArrayBuffer>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_shared_array_buffer);
        (*this).__policy = __policy::__create::<ActionIgnoreArgsSharedArrayBuffer>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ActionIgnoreArgsSharedArrayBuffer,
                ActionIgnoreArgsSharedArrayBuffer::new_move(*__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ActionIgnoreArgsSharedArrayBuffer>())
                    as *mut ActionIgnoreArgsSharedArrayBuffer,
                ActionIgnoreArgsSharedArrayBuffer::new_move(*__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_13(
        this: *mut Self,
        __f: *mut StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_std_function_adaptor_isolate_u32);
        (*this).__policy = __policy::__create::<StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>, StdFunctionAdaptor::<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>::new_move(__f));
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>>()) as *mut StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>, StdFunctionAdaptor::<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>::new_move(__f)) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor_6(this: *mut Self, __f: *mut ActionAdaptor_2) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ActionAdaptor_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_action_adaptor_isolate_u32);
        (*this).__policy = __policy::__create::<ActionAdaptor_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ActionAdaptor_2, ActionAdaptor_2::new_move(__f));
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ActionAdaptor_2>()) as *mut ActionAdaptor_2,
                ActionAdaptor_2::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_114(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_97(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_158(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Node) -> Reduction> {
    #[inline]
    pub unsafe fn __empty_func_node(p1: *const __policy_storage, p2: *mut Node) -> Reduction {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn __call_func_reduction(__buf: *const __policy_storage, mut __args: *mut Node) -> Reduction {
        let func = *(*__buf).__large()
            as *mut StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>;
        __invoke_r_2::<
            StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>,
            *mut *mut Node,
            Reduction,
            StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>,
            *mut Node,
            0,
        >(*func, &raw mut __args)
    }

    #[inline]
    pub unsafe fn __call_func_action_adaptor_node(__buf: *const __policy_storage, __args: *mut Node) -> Reduction {
        let func = *(*__buf).__large() as *mut ActionAdaptor<function_3<*mut Node, Reduction>>;
        __invoke_r_2::<
            ActionAdaptor<function_3<*mut Node, Reduction>>,
            *mut Node,
            Reduction,
            ActionAdaptor<function_3<*mut Node, Reduction>>,
            *mut Node,
            0,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn new_116() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_node),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduction(
        this: *mut Self,
        __f: *mut StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduction);
        (*this).__policy = __policy::__create::<
            StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>,
                StdFunctionAdaptor::<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>,
                >())
                    as *mut StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>,
                StdFunctionAdaptor::<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor_7(
        this: *mut Self,
        __f: *mut ActionAdaptor<function_3<*mut Node, Reduction>>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ActionAdaptor<function_3<*mut Node, Reduction>>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_action_adaptor_node);
        (*this).__policy = __policy::__create::<ActionAdaptor<function_3<*mut Node, Reduction>>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ActionAdaptor<function_3<*mut Node, Reduction>>,
                ActionAdaptor::<function_3<*mut Node, Reduction>>::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ActionAdaptor<function_3<*mut Node, Reduction>>>())
                    as *mut ActionAdaptor<function_3<*mut Node, Reduction>>,
                ActionAdaptor::<function_3<*mut Node, Reduction>>::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_132(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_102(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_209(this: *mut Self) {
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
    pub unsafe fn new_120() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_gc_config),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_142(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_228(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, f64)> {
    #[inline]
    pub unsafe fn __empty_func_f64(p1: *const __policy_storage, p2: f64) { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn new_121() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_f64),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_143(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }
}

impl __policy_func_102 {
    #[inline]
    pub unsafe fn __empty_func_task(
        p1: *const __policy_storage,
        p2: *mut unique_ptr<Task, default_delete<Task>>,
        p3: *const SourceLocation,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_124() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_task),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_146(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_236(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, usize)> {
    #[inline]
    pub unsafe fn __empty_func_usize_2(p1: *const __policy_storage, p2: usize) { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_usize(__buf: *const __policy_storage, __args: usize) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure;
        __invoke_r_void::<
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
        __invoke_r_void::<
            *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2,
            usize,
            SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2,
            usize,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn new_126() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_usize_2),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_142(
        this: *mut Self,
        __f: *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_usize);
        (*this).__policy = __policy::__create::<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_143(
        this: *mut Self,
        __f: *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_usize_2);
        (*this).__policy = __policy::__create::<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn new_copy_149(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_239(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Node)> {
    #[inline]
    pub unsafe fn __empty_func_node_2(p1: *const __policy_storage, p2: *mut Node) { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn new_134() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_node_2),
            __policy: __policy::__create_empty_2(),
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut Node)> {
    #[inline]
    pub unsafe fn __empty_func_node_node(p1: *const __policy_storage, p2: *mut Node, p3: *mut Node) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_135() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_node_node),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_162(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_287(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_119 {
    #[inline]
    pub unsafe fn __empty_func_node_node_node(
        p1: *const __policy_storage,
        p2: *mut Node,
        p3: *mut Node,
        p4: *mut Node,
        p5: *mut Node,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_136() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_node_node_node),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_164(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_289(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_2 {
    #[inline]
    pub unsafe fn __call_func_closure_fuzz_binop_op(
        __buf: *const __policy_storage,
        __args: *const vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Closure;
        __invoke_r_2::<
            *mut Closure,
            *const vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
            bool,
            Closure,
            *const vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut Closure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<Closure>());
        }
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
    pub unsafe fn destroy_8(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Flags<i32, i32, i32>) -> bool> {
    pub unsafe fn __call_func_plain_arbitrary_flags_closure(
        p0: *const __policy_storage,
        p1: *const Flags<i32, i32, i32>,
    ) -> bool {
        Self::__call_func::<Flags<i32, i32, i32>, ArbitraryFlagsClosure_2, *const Flags<i32, i32, i32>, 0>(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_arbitrary_flags_closure(this: *mut Self, __f: *mut ArbitraryFlagsClosure_2) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ArbitraryFlagsClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_arbitrary_flags_closure);
        (*this).__policy = __policy::__create::<ArbitraryFlagsClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ArbitraryFlagsClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ArbitraryFlagsClosure_2>());
        }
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
    pub unsafe fn new_move_2(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_9(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Graph) -> bool> {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_graph(__buf: *const __policy_storage, __args: *const Graph) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut RunWasmSimdTestRunWasmTurbofanRegressStoreInfoCompareCollisionTestTestBodyClosure;
        __invoke_r_2::<
            *mut RunWasmSimdTestRunWasmTurbofanRegressStoreInfoCompareCollisionTestTestBodyClosure,
            *const Graph,
            bool,
            RunWasmSimdTestRunWasmTurbofanRegressStoreInfoCompareCollisionTestTestBodyClosure,
            *const Graph,
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_graph_2(__buf: *const __policy_storage, __args: *const Graph) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure;
        __invoke_r_2::<
            *mut RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure,
            *const Graph,
            bool,
            RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure,
            *const Graph,
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_fn_graph(__buf: *const __policy_storage, __args: *const Graph) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Option<unsafe fn(*const Graph) -> bool>;
        __invoke_r_2::<
            Option<unsafe fn(*const Graph) -> bool>,
            *const Graph,
            bool,
            Option<unsafe fn(*const Graph) -> bool>,
            *const Graph,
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small
                as *mut RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_fn_2(this: *mut Self, __f: Option<unsafe fn(*const Graph) -> bool>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null_fn::<*const Graph>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_fn_graph);
        (*this).__policy = __policy::__create::<Option<unsafe fn(*const Graph) -> bool>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn new_copy_4(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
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
    pub unsafe fn destroy_11(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut string_view) -> bool> {
    pub unsafe fn __call_func_plain_read_files_from_directory_closure(
        p0: *const __policy_storage,
        p1: *mut string_view,
    ) -> bool {
        Self::__call_func::<string_view, ReadFilesFromDirectoryClosure, string_view, 0>(p0, *p1)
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ReadFilesFromDirectoryClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ReadFilesFromDirectoryClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_15(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, f64, f64) -> f64> {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_f64_f64(
        __buf: *const __policy_storage,
        __args: f64,
        __args_2: f64,
    ) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure;
        __invoke_r_6::<CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure, f64, f64, f64>(
            func, __args, __args_2,
        )
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_3(
        this: *mut Self,
        __f: *mut CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_f64_f64);
        (*this).__policy =
            __policy::__create::<CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small
                as *mut CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn new_copy_11(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, f32) -> f64> {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_f32(__buf: *const __policy_storage, __args: f32) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure;
        __invoke_r_2::<
            *mut CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure,
            f32,
            f64,
            CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure,
            f32,
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_4(
        this: *mut Self,
        __f: *mut CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_f32);
        (*this).__policy = __policy::__create::<CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn new_copy_12(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_29(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_7 {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_i32_isize(
        __buf: *const __policy_storage,
        __args: i32,
        __args_2: isize,
        __args_3: f32,
        __args_4: f64,
    ) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure;
        __invoke_r_5::<CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure, i32, isize, f32, f64, f64>(
            func, __args, __args_2, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_5(
        this: *mut Self,
        __f: *mut CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_i32_isize);
        (*this).__policy = __policy::__create::<CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn new_copy_13(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_30(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, isize) -> f64> {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_isize(__buf: *const __policy_storage, __args: isize) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure;
        __invoke_r_2::<
            *mut CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure,
            isize,
            f64,
            CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure,
            isize,
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_6(
        this: *mut Self,
        __f: *mut CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_isize);
        (*this).__policy = __policy::__create::<CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn new_copy_14(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_31(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, i32) -> i32> {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_i32(__buf: *const __policy_storage, __args: i32) -> i32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure;
        __invoke_r_2::<
            *mut CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure,
            i32,
            i32,
            CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure,
            i32,
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_7(
        this: *mut Self,
        __f: *mut CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_i32);
        (*this).__policy = __policy::__create::<CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn new_copy_17(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, i32, i32) -> i32> {
    #[inline]
    pub unsafe fn __call_func_fn_i32(__buf: *const __policy_storage, __args: i32, __args_2: i32) -> i32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Option<unsafe fn(i32, i32) -> i32>;
        __invoke_r_move::<Option<unsafe fn(i32, i32) -> i32>, i32, i32, i32, i32, i32>(*func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn construct_from_fn_5(this: *mut Self, __f: Option<unsafe fn(i32, i32) -> i32>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null_fn_2::<i32, i32, i32>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_fn_i32);
        (*this).__policy = __policy::__create::<Option<unsafe fn(i32, i32) -> i32>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn destroy_36(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_8 {
    #[inline]
    pub unsafe fn __call_func_run_wasm_i32_add_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: i32,
        __args_2: i32,
        __args_3: *mut bool,
    ) -> i32 {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI32AddOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI32AddOnDifferentRegistersClosure, i32, i32, *mut bool, i32>(
            func, __args, __args_2, __args_3,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i32_sub_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: i32,
        __args_2: i32,
        __args_3: *mut bool,
    ) -> i32 {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI32SubOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI32SubOnDifferentRegistersClosure, i32, i32, *mut bool, i32>(
            func, __args, __args_2, __args_3,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i32_mul_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: i32,
        __args_2: i32,
        __args_3: *mut bool,
    ) -> i32 {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI32MulOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI32MulOnDifferentRegistersClosure, i32, i32, *mut bool, i32>(
            func, __args, __args_2, __args_3,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i32_shl_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: i32,
        __args_2: i32,
        __args_3: *mut bool,
    ) -> i32 {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI32ShlOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI32ShlOnDifferentRegistersClosure, i32, i32, *mut bool, i32>(
            func, __args, __args_2, __args_3,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i32_shr_s_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: i32,
        __args_2: i32,
        __args_3: *mut bool,
    ) -> i32 {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI32ShrSOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI32ShrSOnDifferentRegistersClosure, i32, i32, *mut bool, i32>(
            func, __args, __args_2, __args_3,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i32_shr_u_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: i32,
        __args_2: i32,
        __args_3: *mut bool,
    ) -> i32 {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI32ShrUOnDifferentRegistersClosure;
        __invoke_r_i32(func, __args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i32_div_s_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: i32,
        __args_2: i32,
        __args_3: *mut bool,
    ) -> i32 {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI32DivSOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI32DivSOnDifferentRegistersClosure, i32, i32, *mut bool, i32>(
            func, __args, __args_2, __args_3,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i32_div_u_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: i32,
        __args_2: i32,
        __args_3: *mut bool,
    ) -> i32 {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI32DivUOnDifferentRegistersClosure;
        type_traits::__invoke_r_i32::<RunWasmI32DivUOnDifferentRegistersClosure>(func, __args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i32_rem_s_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: i32,
        __args_2: i32,
        __args_3: *mut bool,
    ) -> i32 {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI32RemSOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI32RemSOnDifferentRegistersClosure, i32, i32, *mut bool, i32>(
            func, __args, __args_2, __args_3,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i32_rem_u_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: i32,
        __args_2: i32,
        __args_3: *mut bool,
    ) -> i32 {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI32RemUOnDifferentRegistersClosure;
        type_traits::__invoke_r_i32::<RunWasmI32RemUOnDifferentRegistersClosure>(func, __args, __args_2, __args_3)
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI32RemUOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI32RemUOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_37(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, f64) -> isize> {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_f64(__buf: *const __policy_storage, __args: f64) -> isize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure;
        __invoke_r_2::<
            *mut CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure,
            f64,
            isize,
            CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure,
            f64,
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_8(
        this: *mut Self,
        __f: *mut CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_f64);
        (*this).__policy = __policy::__create::<CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn new_copy_19(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_39(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_9 {
    #[inline]
    pub unsafe fn __call_func_run_wasm_i64_add_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: isize,
        __args_2: isize,
        __args_3: *mut bool,
    ) -> isize {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI64AddOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI64AddOnDifferentRegistersClosure, isize, isize, *mut bool, isize>(
            func, __args, __args_2, __args_3,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i64_sub_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: isize,
        __args_2: isize,
        __args_3: *mut bool,
    ) -> isize {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI64SubOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI64SubOnDifferentRegistersClosure, isize, isize, *mut bool, isize>(
            func, __args, __args_2, __args_3,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i64_mul_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: isize,
        __args_2: isize,
        __args_3: *mut bool,
    ) -> isize {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI64MulOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI64MulOnDifferentRegistersClosure, isize, isize, *mut bool, isize>(
            func, __args, __args_2, __args_3,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i64_shl_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: isize,
        __args_2: isize,
        __args_3: *mut bool,
    ) -> isize {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI64ShlOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI64ShlOnDifferentRegistersClosure, isize, isize, *mut bool, isize>(
            func, __args, __args_2, __args_3,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i64_shr_s_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: isize,
        __args_2: isize,
        __args_3: *mut bool,
    ) -> isize {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI64ShrSOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI64ShrSOnDifferentRegistersClosure, isize, isize, *mut bool, isize>(
            func, __args, __args_2, __args_3,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i64_shr_u_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: isize,
        __args_2: isize,
        __args_3: *mut bool,
    ) -> isize {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI64ShrUOnDifferentRegistersClosure;
        __invoke_r_isize(func, __args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i64_div_s_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: isize,
        __args_2: isize,
        __args_3: *mut bool,
    ) -> isize {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI64DivSOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI64DivSOnDifferentRegistersClosure, isize, isize, *mut bool, isize>(
            func, __args, __args_2, __args_3,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i64_div_u_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: isize,
        __args_2: isize,
        __args_3: *mut bool,
    ) -> isize {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI64DivUOnDifferentRegistersClosure;
        type_traits::__invoke_r_isize::<RunWasmI64DivUOnDifferentRegistersClosure>(func, __args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i64_rem_s_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: isize,
        __args_2: isize,
        __args_3: *mut bool,
    ) -> isize {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI64RemSOnDifferentRegistersClosure;
        __invoke_r_ref::<RunWasmI64RemSOnDifferentRegistersClosure, isize, isize, *mut bool, isize>(
            func, __args, __args_2, __args_3,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_i64_rem_u_on_different_registers_closure(
        __buf: *const __policy_storage,
        __args: isize,
        __args_2: isize,
        __args_3: *mut bool,
    ) -> isize {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmI64RemUOnDifferentRegistersClosure;
        type_traits::__invoke_r_isize::<RunWasmI64RemUOnDifferentRegistersClosure>(func, __args, __args_2, __args_3)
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunWasmI64RemUOnDifferentRegistersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunWasmI64RemUOnDifferentRegistersClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_41(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, i16, i16) -> i16> {
    #[inline]
    pub unsafe fn __call_func_fn_i16(__buf: *const __policy_storage, __args: i16, __args_2: i16) -> i16 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Option<unsafe fn(i16, i16) -> i16>;
        __invoke_r_move::<Option<unsafe fn(i16, i16) -> i16>, i16, i16, i16, i16, i16>(*func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn construct_from_fn_6(this: *mut Self, __f: Option<unsafe fn(i16, i16) -> i16>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null_fn_2::<i16, i16, i16>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_fn_i16);
        (*this).__policy = __policy::__create::<Option<unsafe fn(i16, i16) -> i16>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn destroy_42(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, u32, u32) -> u32> {
    #[inline]
    pub unsafe fn __call_func_u32(__buf: *const __policy_storage, __args: u32, __args_2: u32) -> u32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut plus<u32>;
        __invoke_r_move::<plus<u32>, u32, u32, u32, u32, u32>(*func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn construct_from_u32(this: *mut Self, __f: plus<u32>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<plus<u32>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_u32);
        (*this).__policy = __policy::__create::<plus<u32>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut plus<u32>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<plus<u32>>());
        }
    }

    #[inline]
    pub unsafe fn destroy_151(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> usize> {
    #[inline]
    pub unsafe fn __call_func_usize_once_impl(__buf: *const __policy_storage) -> usize {
        let func = *(*__buf).__large() as *mut StdFunctionAdaptor<OnceImpl<i32, usize>>;
        __invoke_r::<StdFunctionAdaptor<OnceImpl<i32, usize>>, usize, StdFunctionAdaptor<OnceImpl<i32, usize>>, (), ()>(
            *func,
        )
    }

    #[inline]
    pub unsafe fn __call_func_usize_impl(__buf: *const __policy_storage) -> usize {
        let func = *(*__buf).__large() as *mut ReturnActionImpl<i32, usize>;
        __invoke_r::<ReturnActionImpl<i32, usize>, usize, ReturnActionImpl<i32, usize>, (), ()>(*func)
    }

    #[inline]
    pub unsafe fn __call_func_action_adaptor(__buf: *const __policy_storage) -> usize {
        let func = *(*__buf).__large() as *mut ActionAdaptor<function_2<usize>>;
        __invoke_r::<ActionAdaptor<function_2<usize>>, usize, ActionAdaptor<function_2<usize>>, (), ()>(*func)
    }

    #[inline]
    pub unsafe fn construct_from_usize_once_impl(this: *mut Self, __f: *mut StdFunctionAdaptor<OnceImpl<i32, usize>>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const StdFunctionAdaptor<OnceImpl<i32, usize>>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_usize_once_impl);
        (*this).__policy = __policy::__create::<StdFunctionAdaptor<OnceImpl<i32, usize>>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut StdFunctionAdaptor<OnceImpl<i32, usize>>,
                StdFunctionAdaptor::<OnceImpl<i32, usize>>::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StdFunctionAdaptor<OnceImpl<i32, usize>>>())
                    as *mut StdFunctionAdaptor<OnceImpl<i32, usize>>,
                StdFunctionAdaptor::<OnceImpl<i32, usize>>::new_move(__f),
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn construct_from_action_adaptor_2(this: *mut Self, __f: *mut ActionAdaptor<function_2<usize>>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ActionAdaptor<function_2<usize>>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_action_adaptor);
        (*this).__policy = __policy::__create::<ActionAdaptor<function_2<usize>>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ActionAdaptor<function_2<usize>>,
                ActionAdaptor::<function_2<usize>>::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ActionAdaptor<function_2<usize>>>())
                    as *mut ActionAdaptor<function_2<usize>>,
                ActionAdaptor::<function_2<usize>>::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_move_93(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, u16, u16) -> u16> {
    #[inline]
    pub unsafe fn __call_func_u16(__buf: *const __policy_storage, __args: u16, __args_2: u16) -> u16 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut plus<u16>;
        __invoke_r_move::<plus<u16>, u16, u16, u16, u16, u16>(*func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn construct_from_u16(this: *mut Self, __f: plus<u16>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<plus<u16>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_u16);
        (*this).__policy = __policy::__create::<plus<u16>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut plus<u16>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<plus<u16>>());
        }
    }

    #[inline]
    pub unsafe fn destroy_154(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> MaybeLocal<v8_value::Value>> {
    #[inline]
    pub unsafe fn __call_func_indexed_iterable_to_list_callback_closure(
        __buf: *const __policy_storage,
    ) -> MaybeLocal<v8_value::Value> {
        let func = *(*__buf).__large() as *mut IndexedIterableToListCallbackClosure;
        __invoke_r::<
            *mut IndexedIterableToListCallbackClosure,
            MaybeLocal<v8_value::Value>,
            IndexedIterableToListCallbackClosure,
            (),
            (),
        >(func)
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<BoolT>> {
    #[inline]
    pub unsafe fn __call_func_logical_or_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut LogicalOrClosure;
        __invoke_r::<*mut LogicalOrClosure, TNode<BoolT>, LogicalOrClosure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_logical_and_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut LogicalAndClosure;
        __invoke_r::<*mut LogicalAndClosure, TNode<BoolT>, LogicalAndClosure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_logical_any_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut LogicalAnyClosure;
        __invoke_r::<*mut LogicalAnyClosure, TNode<BoolT>, LogicalAnyClosure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_logical_any_closure_2(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = *(*__buf).__large() as *mut LogicalAnyClosureBoolT;
        __invoke_r::<*mut LogicalAnyClosureBoolT, TNode<BoolT>, LogicalAnyClosureBoolT, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_logical_any_closure_3(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = *(*__buf).__large() as *mut LogicalAnyClosureTestBodyClosure;
        __invoke_r::<*mut LogicalAnyClosureTestBodyClosure, TNode<BoolT>, LogicalAnyClosureTestBodyClosure, (), ()>(
            func,
        )
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure;
        __invoke_r::<
            *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure,
            TNode<BoolT>,
            CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure,
            (),
            (),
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
            (),
            (),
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
            (),
            (),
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn construct_from_test_body_closure_22(
        this: *mut Self,
        __f: *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_23(
        this: *mut Self,
        __f: *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_24(
        this: *mut Self,
        __f: *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_3);
        (*this).__policy = __policy::__create::<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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

impl __policy_func<unsafe fn(*const __policy_storage, *mut Zone) -> *mut CallDescriptor> {
    #[inline]
    pub unsafe fn __call_func_code_assembler_tester_closure_zone_3(
        __buf: *const __policy_storage,
        __args: *mut Zone,
    ) -> *mut CallDescriptor {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeAssemblerTesterClosure;
        __invoke_r_2::<
            *mut CodeAssemblerTesterClosure,
            *mut Zone,
            *mut CallDescriptor,
            CodeAssemblerTesterClosure,
            *mut Zone,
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeAssemblerTesterClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeAssemblerTesterClosure>()) as *mut CodeAssemblerTesterClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Node, *const ObservableNodeState) -> i32> {
    pub unsafe fn __call_func_plain_compile_run_with_node_observer_closure(
        p0: *const __policy_storage,
        p1: *const Node,
        p2: *const ObservableNodeState,
    ) -> i32 {
        Self::__call_func_4::<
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
        Self::__call_func_4::<
            *const Node,
            *const ObservableNodeState,
            NodeObserverObservation,
            TestSloppyEqualityFactoryOperatorChangeClosure_2,
        >(p0, p1, p2) as i32
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_node_observable_node_state(
        __buf: *const __policy_storage,
        __args: *const Node,
        __args_2: *const ObservableNodeState,
    ) -> NodeObserverObservation {
        let func = *(*__buf).__large() as *mut VerifyTypeTestTestVerifyTypeTestTestBodyClosure;
        __invoke_r_6::<
            VerifyTypeTestTestVerifyTypeTestTestBodyClosure,
            *const Node,
            *const ObservableNodeState,
            NodeObserverObservation,
        >(func, __args, __args_2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_node(
        p0: *const __policy_storage,
        p1: *const Node,
        p2: *const ObservableNodeState,
    ) -> i32 {
        Self::__call_func_test_body_closure_node_observable_node_state(p0, p1, p2) as i32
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_25(
        this: *mut Self,
        __f: *mut VerifyTypeTestTestVerifyTypeTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const VerifyTypeTestTestVerifyTypeTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_node);
        (*this).__policy = __policy::__create::<VerifyTypeTestTestVerifyTypeTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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

impl __policy_func<unsafe fn(*const __policy_storage, *mut Type) -> Type> {
    pub unsafe fn __call_func_plain_test_unary_monotonicity_closure(
        p0: *const __policy_storage,
        p1: *mut Type,
    ) -> Type {
        Self::__call_func::<Type, TestUnaryMonotonicityClosure, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_6(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_15, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_5(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_4, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_7(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_27, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_26(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_18(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_28, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_30(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_11, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_9(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_5, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_15(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_13, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_23(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_2, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_25(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_9, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_24(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_8, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_34, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_12(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_16, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_33(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_33, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_35(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_31, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_34(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_7, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_27(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_30, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_14(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_19, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_28(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_18, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_3(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_35, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_2(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_3, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_11(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_17, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_8(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_14, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_22(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_24, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_32(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_26, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_19(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_12, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_13(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_10, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_20(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_6, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_10(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_32, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_31(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_23, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_21(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_25, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_29(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_20, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_17(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_29, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_16(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_22, Type, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_4(p0: *const __policy_storage, p1: *mut Type) -> Type {
        Self::__call_func::<Type, TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_21, Type, 0>(p0, *p1)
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut TestUnaryMonotonicityClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TestUnaryMonotonicityClosure>()) as *mut TestUnaryMonotonicityClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_39(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_26);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_27(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_23);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_56(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_2);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_26(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_5);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_44(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_5,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_5>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_9);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_5>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_48(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_6,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_6>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_20);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_6>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_41(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_7,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_7>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_34);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_7>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_55(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_8,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_8>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_24);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_8>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_53(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_9,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_9>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_25);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_9>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_60(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_10,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_10>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_13);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_10>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_40(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_11,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_11>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_30);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_11>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_31(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_12,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_12>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_19);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_12>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_57(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_13,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_13>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_15);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_13>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_49(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_14,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_14>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_8);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_14>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_29(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_15,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_15>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_6);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_15>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_52(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_16,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_16>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_12);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_16>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_28(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_17,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_17>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_11);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_17>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_43(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_18,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_18>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_28);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_18>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_51(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_19,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_19>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_14);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_19>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_34(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_20,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_20>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_29);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_20>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_50(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_21,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_21>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_4);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_21>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_42(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_22,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_22>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_16);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_22>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_35(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_23,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_23>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_31);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_23>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_33(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_24,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_24>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_22);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_24>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_47(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_25,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_25>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_21);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_25>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_54(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_26,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_26>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_32);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_26>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_30(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_27,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_27>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_7);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_27>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_38(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_28,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_28>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_18);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_28>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_37(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_29,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_29>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_17);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_29>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_59(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_30,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_30>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_27);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_30>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_32(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_31,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_31>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_35);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_31>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_45(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_32,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_32>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_10);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_32>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_46(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_33,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_33>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_33);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_33>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_36(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_34,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_34>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_34>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_58(
        this: *mut Self,
        __f: *mut TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_35,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_35>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_3);
        (*this).__policy = __policy::__create::<TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_35>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn new_copy_133(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_210(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Type, *mut Type) -> Type> {
    pub unsafe fn __call_func_plain_test_binary_monotonicity_closure(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_4::<Type, Type, Type, TestBinaryMonotonicityClosure>(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_7(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<Type, Type, Type, TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure>(
            p0, *p1, *p2,
        )
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_3(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<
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
        Self::__call_func_4::<Type, Type, Type, TyperTestManualOperationNumberMaxTestTestBodyClosure>(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_body_closure_type_type_34(
        p0: *const __policy_storage,
        p1: *mut Type,
        p2: *mut Type,
    ) -> Type {
        Self::__call_func_4::<Type, Type, Type, TyperTestManualOperationNumberMinTestTestBodyClosure>(p0, *p1, *p2)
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut TestBinaryMonotonicityClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TestBinaryMonotonicityClosure>()) as *mut TestBinaryMonotonicityClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_76(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_73(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_74(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_70(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_65(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_67(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_63(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_62(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_66(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_68(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_72(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_71(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_64(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_75(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_69(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_61(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_85(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_86(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_82(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_87(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_90(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_83(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_78(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_89(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_77(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_88(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_84(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_79(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_81(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_80(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_92(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_91(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_93(
        this: *mut Self,
        __f: *mut TyperTestManualOperationNumberMaxTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestManualOperationNumberMaxTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_33);
        (*this).__policy = __policy::__create::<TyperTestManualOperationNumberMaxTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_94(
        this: *mut Self,
        __f: *mut TyperTestManualOperationNumberMinTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TyperTestManualOperationNumberMinTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_type_type_34);
        (*this).__policy = __policy::__create::<TyperTestManualOperationNumberMinTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn new_copy_134(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_211(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> {
    #[inline]
    pub unsafe fn __call_func_reduce_new_array_closure(__buf: *const __policy_storage) -> V<Word32> {
        let func = *(*__buf).__large()
            as *mut ReduceNewArrayClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >;
        __invoke_r::<
            *mut ReduceNewArrayClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
            V<Word32>,
            ReduceNewArrayClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
            List1GraphEmitter,
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_double_array_min_max_closure(__buf: *const __policy_storage) -> V<Word32> {
        let func = *(*__buf).__large()
            as *mut ReduceDoubleArrayMinMaxClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >;
        __invoke_r::<
            *mut ReduceDoubleArrayMinMaxClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
            V<Word32>,
            ReduceDoubleArrayMinMaxClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
            List1GraphEmitter,
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_create_substring_closure(__buf: *const __policy_storage) -> V<Word32> {
        let func = *(*__buf).__large()
            as *mut MachineLoweringReducerCreateSubstringClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >;
        __invoke_r::<
            *mut MachineLoweringReducerCreateSubstringClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
            V<Word32>,
            MachineLoweringReducerCreateSubstringClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
            List1GraphEmitter,
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_create_substring_closure_3(__buf: *const __policy_storage) -> V<Word32> {
        let func = *(*__buf).__large()
            as *mut MachineLoweringReducerCreateSubstringClosure_2<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >;
        __invoke_r::<
            *mut MachineLoweringReducerCreateSubstringClosure_2<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
            V<Word32>,
            MachineLoweringReducerCreateSubstringClosure_2<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
            List1GraphEmitter,
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_locale_compare_intl_closure(__buf: *const __policy_storage) -> V<Word32> {
        let func = *(*__buf).__large()
            as *mut ReduceStringLocaleCompareIntlClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >;
        __invoke_r::<
            *mut ReduceStringLocaleCompareIntlClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
            V<Word32>,
            ReduceStringLocaleCompareIntlClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
            List1GraphEmitter,
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_4(__buf: *const __policy_storage) -> V<Word32> {
        let func = *(*__buf).__large()
            as *mut LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance;
        __invoke_r::<
            *mut LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance,
            V<Word32>,
            LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_5(__buf: *const __policy_storage) -> V<Word32> {
        let func = *(*__buf).__large()
            as *mut LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance;
        __invoke_r::<
            *mut LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance,
            V<Word32>,
            LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_6(__buf: *const __policy_storage) -> V<Word32> {
        let func = *(*__buf).__large()
            as *mut LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance;
        __invoke_r::<
            *mut LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance,
            V<Word32>,
            LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_7(__buf: *const __policy_storage) -> V<Word32> {
        let func = *(*__buf).__large()
            as *mut LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance;
        __invoke_r::<
            *mut LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance,
            V<Word32>,
            LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn construct_from_reduce_new_array_closure(
        this: *mut Self,
        __f: *mut ReduceNewArrayClosure<
            EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
            AssemblerMachineLoweringReducer,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const ReduceNewArrayClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_new_array_closure);
        (*this).__policy = __policy::__create::<
            ReduceNewArrayClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ReduceNewArrayClosure<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                        AssemblerMachineLoweringReducer,
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    ReduceNewArrayClosure<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                        AssemblerMachineLoweringReducer,
                    >,
                >())
                    as *mut ReduceNewArrayClosure<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                        AssemblerMachineLoweringReducer,
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_double_array_min_max_closure(
        this: *mut Self,
        __f: *mut ReduceDoubleArrayMinMaxClosure<
            EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
            AssemblerMachineLoweringReducer,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const ReduceDoubleArrayMinMaxClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_double_array_min_max_closure);
        (*this).__policy = __policy::__create::<
            ReduceDoubleArrayMinMaxClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ReduceDoubleArrayMinMaxClosure<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                        AssemblerMachineLoweringReducer,
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    ReduceDoubleArrayMinMaxClosure<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                        AssemblerMachineLoweringReducer,
                    >,
                >())
                    as *mut ReduceDoubleArrayMinMaxClosure<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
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
            EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
            AssemblerMachineLoweringReducer,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const MachineLoweringReducerCreateSubstringClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_create_substring_closure);
        (*this).__policy = __policy::__create::<
            MachineLoweringReducerCreateSubstringClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut MachineLoweringReducerCreateSubstringClosure<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                        AssemblerMachineLoweringReducer,
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    MachineLoweringReducerCreateSubstringClosure<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                        AssemblerMachineLoweringReducer,
                    >,
                >())
                    as *mut MachineLoweringReducerCreateSubstringClosure<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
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
            EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
            AssemblerMachineLoweringReducer,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const MachineLoweringReducerCreateSubstringClosure_2<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_create_substring_closure_3);
        (*this).__policy = __policy::__create::<
            MachineLoweringReducerCreateSubstringClosure_2<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut MachineLoweringReducerCreateSubstringClosure_2<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                        AssemblerMachineLoweringReducer,
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    MachineLoweringReducerCreateSubstringClosure_2<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                        AssemblerMachineLoweringReducer,
                    >,
                >())
                    as *mut MachineLoweringReducerCreateSubstringClosure_2<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                        AssemblerMachineLoweringReducer,
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_locale_compare_intl_closure(
        this: *mut Self,
        __f: *mut ReduceStringLocaleCompareIntlClosure<
            EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
            AssemblerMachineLoweringReducer,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<
            *const ReduceStringLocaleCompareIntlClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_locale_compare_intl_closure);
        (*this).__policy = __policy::__create::<
            ReduceStringLocaleCompareIntlClosure<
                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                AssemblerMachineLoweringReducer,
            >,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ReduceStringLocaleCompareIntlClosure<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                        AssemblerMachineLoweringReducer,
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    ReduceStringLocaleCompareIntlClosure<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                        AssemblerMachineLoweringReducer,
                    >,
                >())
                    as *mut ReduceStringLocaleCompareIntlClosure<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                        AssemblerMachineLoweringReducer,
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_95(
        this: *mut Self,
        __f: *mut LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance>(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_4);
        (*this).__policy =
            __policy::__create::<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn construct_from_test_body_closure_96(
        this: *mut Self,
        __f: *mut LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance>(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_5);
        (*this).__policy =
            __policy::__create::<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn construct_from_test_body_closure_97(
        this: *mut Self,
        __f: *mut LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_6);
        (*this).__policy =
            __policy::__create::<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn construct_from_test_body_closure_98(
        this: *mut Self,
        __f: *mut LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_7);
        (*this).__policy = __policy::__create::<
            LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn __call_func_test_body_closure_8(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure;
        __invoke_r_ref_void_2::<
            *mut MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure,
            MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_9(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure;
        __invoke_r_ref_void_2::<
            *mut MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure,
            MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_10(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure;
        __invoke_r_ref_void_2::<
            *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure,
            MicrotaskQueueTestBufferGrowthTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_11(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2;
        __invoke_r_ref_void_2::<
            *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2,
            MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_12(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3;
        __invoke_r_ref_void_2::<
            *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3,
            MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_13(__buf: *const __policy_storage) {}

    #[inline]
    pub unsafe fn __call_func_test_body_closure_14(__buf: *const __policy_storage) {}

    #[inline]
    pub unsafe fn __call_func_test_body_closure_15(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure;
        __invoke_r_ref_void_2::<
            *mut MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure,
            MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_16(__buf: *const __policy_storage) {}

    #[inline]
    pub unsafe fn __call_func_test_body_closure_17(__buf: *const __policy_storage) {
        let func =
            *(*__buf).__large() as *mut CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure;
        __invoke_r_ref_void_2::<
            *mut CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure,
            CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_18(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure;
        __invoke_r_ref_void_2::<
            *mut CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure,
            CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_19(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure;
        __invoke_r_ref_void_2::<
            *mut GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure,
            GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_20(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2;
        __invoke_r_ref_void_2::<
            *mut GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2,
            GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_21(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure;
        __invoke_r_ref_void_2::<
            *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure,
            InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_22(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2;
        __invoke_r_ref_void_2::<
            *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2,
            InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_23(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3;
        __invoke_r_ref_void_2::<
            *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3,
            InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_24(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4;
        __invoke_r_ref_void_2::<
            *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4,
            InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_set_time_and_wake_up_runner_closure(__buf: *const __policy_storage) {}

    #[inline]
    pub unsafe fn __call_func_test_body_closure_25(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure;
        __invoke_r_ref_void_2::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure,
            DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_26(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2;
        __invoke_r_ref_void_2::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2,
            DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_27(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3;
        __invoke_r_ref_void_2::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3,
            DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_28(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure;
        __invoke_r_ref_void_2::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure,
            DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_29(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2;
        __invoke_r_ref_void_2::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2,
            DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_30(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3;
        __invoke_r_ref_void_2::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3,
            DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_31(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure;
        __invoke_r_ref_void_2::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure,
            DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_32(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2;
        __invoke_r_ref_void_2::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2,
            DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_33(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3;
        __invoke_r_ref_void_2::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3,
            DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_34(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure;
        __invoke_r_ref_void_2::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure,
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_35(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2;
        __invoke_r_ref_void_2::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2,
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_36(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3;
        __invoke_r_ref_void_2::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3,
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_37(__buf: *const __policy_storage) {
        let func = *(*__buf).__large()
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure;
        __invoke_r_ref_void_2::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure,
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_38(__buf: *const __policy_storage) {
        let func = *(*__buf).__large()
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2;
        __invoke_r_ref_void_2::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2,
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_39(__buf: *const __policy_storage) {
        let func = *(*__buf).__large()
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3;
        __invoke_r_ref_void_2::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3,
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_40(__buf: *const __policy_storage) {
        let func = *(*__buf).__large()
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4;
        __invoke_r_ref_void_2::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4,
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_41(__buf: *const __policy_storage) {
        let func = *(*__buf).__large()
            as *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5;
        __invoke_r_ref_void_2::<
            *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5,
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_42(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_3;
        __invoke_r_ref_void_2::<
            *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_3,
            SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_3,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_wasm_remove_break_point_closure(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmWasmRemoveBreakPointClosure;
        __invoke_r_ref_void_2::<*mut RunWasmWasmRemoveBreakPointClosure, RunWasmWasmRemoveBreakPointClosure>(func);
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_wasm_remove_last_break_point_closure(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunWasmWasmRemoveLastBreakPointClosure;
        __invoke_r_ref_void_2::<*mut RunWasmWasmRemoveLastBreakPointClosure, RunWasmWasmRemoveLastBreakPointClosure>(
            func,
        );
    }

    #[inline]
    pub unsafe fn __call_func_run_wasm_wasm_remove_all_break_point_closure(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut RunWasmWasmRemoveAllBreakPointClosure;
        __invoke_r_ref_void_2::<*mut RunWasmWasmRemoveAllBreakPointClosure, RunWasmWasmRemoveAllBreakPointClosure>(
            func,
        );
    }

    #[inline]
    pub unsafe fn __call_func_break_point_closure(__buf: *const __policy_storage) {}

    #[inline]
    pub unsafe fn __call_func_test_body_closure_43(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GTestTestAdaptorTestBodyClosure;
        __invoke_r_ref_void_2::<*mut GTestTestAdaptorTestBodyClosure, GTestTestAdaptorTestBodyClosure>(func);
    }

    #[inline]
    pub unsafe fn __call_func_configuration_closure(__buf: *const __policy_storage) {}

    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor(__buf: *const __policy_storage) {
        let func =
            *(*__buf).__large() as *mut StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>;
        __invoke_r_ref_void_2::<
            StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>,
            StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>,
        >(*func);
    }

    #[inline]
    pub unsafe fn __call_func_action_adaptor_2(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut ActionAdaptor<function_6>;
        __invoke_r_ref_void_2::<ActionAdaptor<function_6>, ActionAdaptor<function_6>>(*func);
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_99(
        this: *mut Self,
        __f: *mut MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_8);
        (*this).__policy = __policy::__create::<MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_100(
        this: *mut Self,
        __f: *mut MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_9);
        (*this).__policy = __policy::__create::<MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_101(
        this: *mut Self,
        __f: *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const MicrotaskQueueTestBufferGrowthTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_10);
        (*this).__policy = __policy::__create::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_102(
        this: *mut Self,
        __f: *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_11);
        (*this).__policy = __policy::__create::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_103(
        this: *mut Self,
        __f: *mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_12);
        (*this).__policy = __policy::__create::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_104(
        this: *mut Self,
        __f: *mut MicrotaskQueueTestVisitRootTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const MicrotaskQueueTestVisitRootTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_13);
        (*this).__policy = __policy::__create::<MicrotaskQueueTestVisitRootTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut MicrotaskQueueTestVisitRootTestTestBodyClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<MicrotaskQueueTestVisitRootTestTestBodyClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_105(
        this: *mut Self,
        __f: *mut MicrotaskQueueTestVisitRootTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const MicrotaskQueueTestVisitRootTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_14);
        (*this).__policy = __policy::__create::<MicrotaskQueueTestVisitRootTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut MicrotaskQueueTestVisitRootTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<MicrotaskQueueTestVisitRootTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_106(
        this: *mut Self,
        __f: *mut MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_15);
        (*this).__policy = __policy::__create::<MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_107(
        this: *mut Self,
        __f: *mut CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_16);
        (*this).__policy =
            __policy::__create::<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn construct_from_test_body_closure_108(
        this: *mut Self,
        __f: *mut CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_17);
        (*this).__policy =
            __policy::__create::<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn construct_from_test_body_closure_109(
        this: *mut Self,
        __f: *mut CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_18);
        (*this).__policy = __policy::__create::<CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_110(
        this: *mut Self,
        __f: *mut GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_19);
        (*this).__policy = __policy::__create::<GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_111(
        this: *mut Self,
        __f: *mut GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_20);
        (*this).__policy = __policy::__create::<GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_112(
        this: *mut Self,
        __f: *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_21);
        (*this).__policy = __policy::__create::<
            InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_113(
        this: *mut Self,
        __f: *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_22);
        (*this).__policy = __policy::__create::<
            InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_114(
        this: *mut Self,
        __f: *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_23);
        (*this).__policy = __policy::__create::<
            InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_115(
        this: *mut Self,
        __f: *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_24);
        (*this).__policy = __policy::__create::<
            InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SetTimeAndWakeUpRunnerClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<SetTimeAndWakeUpRunnerClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_116(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_25);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_117(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_26);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_118(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_27);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_119(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_28);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_120(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_29);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_121(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_30);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_122(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_31);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_123(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_32);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_124(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_33);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_125(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_34);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_126(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_35);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_127(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_36);
        (*this).__policy =
            __policy::__create::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_128(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_37);
        (*this).__policy = __policy::__create::<
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn construct_from_test_body_closure_129(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_38);
        (*this).__policy = __policy::__create::<
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn construct_from_test_body_closure_130(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_39);
        (*this).__policy = __policy::__create::<
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn construct_from_test_body_closure_131(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_40);
        (*this).__policy = __policy::__create::<
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn construct_from_test_body_closure_132(
        this: *mut Self,
        __f: *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_41);
        (*this).__policy = __policy::__create::<
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn construct_from_test_body_closure_133(
        this: *mut Self,
        __f: *mut SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_42);
        (*this).__policy = __policy::__create::<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut BreakPointClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<BreakPointClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_134(this: *mut Self, __f: *mut GTestTestAdaptorTestBodyClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const GTestTestAdaptorTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_43);
        (*this).__policy = __policy::__create::<GTestTestAdaptorTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ConfigurationClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ConfigurationClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_std_function_adaptor_14(
        this: *mut Self,
        __f: *mut StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_std_function_adaptor);
        (*this).__policy =
            __policy::__create::<StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>,
                StdFunctionAdaptor::<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>,
                >())
                    as *mut StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>,
                StdFunctionAdaptor::<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_action_adaptor_8(this: *mut Self, __f: *mut ActionAdaptor<function_6>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ActionAdaptor<function_6>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_action_adaptor_2);
        (*this).__policy = __policy::__create::<ActionAdaptor<function_6>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ActionAdaptor<function_6>,
                ActionAdaptor::<function_6>::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ActionAdaptor<function_6>>()) as *mut ActionAdaptor<function_6>,
                ActionAdaptor::<function_6>::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn assign_move_fn_3(this: *mut Self, __f: *mut Self) -> *mut Self {
        Self::assign_90(this, std::ptr::null_mut::<rt::c_void>());
        (*this).__buf = (*__f).__buf;
        (*this).__func = (*__f).__func;
        (*this).__policy = (*__f).__policy;
        (*__f).__policy = __policy::__create_empty_2();
        (*__f).__func = None;
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const i32, bool)> {
    #[inline]
    pub unsafe fn __call_func_build_entire_dfa_closure(
        __buf: *const __policy_storage,
        __args: *const i32,
        __args_2: bool,
    ) {
        let func = *(*__buf).__large() as *mut BuildEntireDFAClosure;
        __invoke_r_void_5::<BuildEntireDFAClosure, *const i32, bool>(func, __args, __args_2);
    }

    #[inline]
    pub unsafe fn construct_from_build_entire_dfa_closure(this: *mut Self, __f: *mut BuildEntireDFAClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const BuildEntireDFAClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_entire_dfa_closure);
        (*this).__policy = __policy::__create::<BuildEntireDFAClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut BuildEntireDFAClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<BuildEntireDFAClosure>()) as *mut BuildEntireDFAClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_220(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)> {
    #[inline]
    pub unsafe fn __call_func_run_stream_test_incremental_caching_closure(
        __buf: *const __policy_storage,
        __args: *const shared_ptr<NativeModule>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunStreamTestIncrementalCachingClosure;
        __invoke_r_void::<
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
        __invoke_r_void::<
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
        __invoke_r_void::<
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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

impl __policy_func<unsafe fn(*const __policy_storage, *const ParseInfo, *mut DeclarationScope)> {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_parse_info(
        __buf: *const __policy_storage,
        __args: *const ParseInfo,
        __args_2: *mut DeclarationScope,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ParsingTestLexicalLoopVariableTestTestBodyClosure;
        __invoke_r_void_5::<ParsingTestLexicalLoopVariableTestTestBodyClosure, *const ParseInfo, *mut DeclarationScope>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_parse_info_2(
        __buf: *const __policy_storage,
        __args: *const ParseInfo,
        __args_2: *mut DeclarationScope,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ParsingTestLexicalLoopVariableTestTestBodyClosure_2;
        __invoke_r_void_5::<ParsingTestLexicalLoopVariableTestTestBodyClosure_2, *const ParseInfo, *mut DeclarationScope>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_parse_info_3(
        __buf: *const __policy_storage,
        __args: *const ParseInfo,
        __args_2: *mut DeclarationScope,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ParsingTestLexicalLoopVariableTestTestBodyClosure_3;
        __invoke_r_void_5::<ParsingTestLexicalLoopVariableTestTestBodyClosure_3, *const ParseInfo, *mut DeclarationScope>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_parse_info_4(
        __buf: *const __policy_storage,
        __args: *const ParseInfo,
        __args_2: *mut DeclarationScope,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ParsingTestLexicalLoopVariableTestTestBodyClosure_4;
        __invoke_r_void_5::<ParsingTestLexicalLoopVariableTestTestBodyClosure_4, *const ParseInfo, *mut DeclarationScope>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_135(
        this: *mut Self,
        __f: *mut ParsingTestLexicalLoopVariableTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ParsingTestLexicalLoopVariableTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_parse_info);
        (*this).__policy = __policy::__create::<ParsingTestLexicalLoopVariableTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ParsingTestLexicalLoopVariableTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ParsingTestLexicalLoopVariableTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_136(
        this: *mut Self,
        __f: *mut ParsingTestLexicalLoopVariableTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ParsingTestLexicalLoopVariableTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_parse_info_2);
        (*this).__policy = __policy::__create::<ParsingTestLexicalLoopVariableTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ParsingTestLexicalLoopVariableTestTestBodyClosure_2;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<ParsingTestLexicalLoopVariableTestTestBodyClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_137(
        this: *mut Self,
        __f: *mut ParsingTestLexicalLoopVariableTestTestBodyClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ParsingTestLexicalLoopVariableTestTestBodyClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_parse_info_3);
        (*this).__policy = __policy::__create::<ParsingTestLexicalLoopVariableTestTestBodyClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ParsingTestLexicalLoopVariableTestTestBodyClosure_3;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<ParsingTestLexicalLoopVariableTestTestBodyClosure_3>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_138(
        this: *mut Self,
        __f: *mut ParsingTestLexicalLoopVariableTestTestBodyClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ParsingTestLexicalLoopVariableTestTestBodyClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_parse_info_4);
        (*this).__policy = __policy::__create::<ParsingTestLexicalLoopVariableTestTestBodyClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ParsingTestLexicalLoopVariableTestTestBodyClosure_4;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<ParsingTestLexicalLoopVariableTestTestBodyClosure_4>());
        }
    }

    #[inline]
    pub unsafe fn destroy_223(this: *mut Self) {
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
        __invoke_r_void::<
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
        __invoke_r_void::<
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
        __invoke_r_void::<*mut JSEqualClosure, *const Node, JSEqualClosure, *const Node, ()>(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_operator_change_closure(__buf: *const __policy_storage, __args: *const Node) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestSloppyEqualityFactoryOperatorChangeClosure;
        __invoke_r_void::<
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
        __invoke_r_void::<
            *mut VerifyTypeTestTestVerifyTypeTestTestBodyClosure_2,
            *const Node,
            VerifyTypeTestTestVerifyTypeTestTestBodyClosure_2,
            *const Node,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_compile_run_with_node_observer_closure_2(
        this: *mut Self,
        __f: *mut CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_compile_run_with_node_observer_closure);
        (*this).__policy = __policy::__create::<CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut JSEqualClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<JSEqualClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_operator_change_closure_2(
        this: *mut Self,
        __f: *mut TestSloppyEqualityFactoryOperatorChangeClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestSloppyEqualityFactoryOperatorChangeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_operator_change_closure);
        (*this).__policy = __policy::__create::<TestSloppyEqualityFactoryOperatorChangeClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_139(
        this: *mut Self,
        __f: *mut VerifyTypeTestTestVerifyTypeTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const VerifyTypeTestTestVerifyTypeTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_node);
        (*this).__policy = __policy::__create::<VerifyTypeTestTestVerifyTypeTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        __invoke_r_void::<*mut TSSimd256VerifyScopeClosure, *const Graph, TSSimd256VerifyScopeClosure, *const Graph, ()>(
            func, __args,
        );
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn new_copy_140(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_226(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut shared_ptr<NativeModule>)> {
    #[inline]
    pub unsafe fn __call_func_test_module_sharing_between_isolates_closure(
        __buf: *const __policy_storage,
        __args: *mut shared_ptr<NativeModule>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestModuleSharingBetweenIsolatesClosure;
        __invoke_r_native_module::<TestModuleSharingBetweenIsolatesClosure, *mut shared_ptr<NativeModule>>(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn new_move_109(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_234(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut VariantWasmModuleObject)> {
    pub unsafe fn __call_func_plain_test_body_closure_wasm_module_object(
        p0: *const __policy_storage,
        p1: *mut VariantWasmModuleObject,
    ) {
        Self::__call_func_move::<ApiWasmTestWasmModuleCompilationBasicTestTestBodyClosure>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_finish_module_compilation_closure(
        p0: *const __policy_storage,
        p1: *mut VariantWasmModuleObject,
    ) {
        Self::__call_func_move::<FinishModuleCompilationClosure>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_test_body_closure_wasm_module_object_2(
        p0: *const __policy_storage,
        p1: *mut VariantWasmModuleObject,
    ) {
        Self::__call_func_move::<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_run_stream_finish_stream_in_api_interrupt_is_deferred_closure(
        p0: *const __policy_storage,
        p1: *mut VariantWasmModuleObject,
    ) {
        Self::__call_func_move::<RunStreamFinishStreamInApiInterruptIsDeferredClosure_3>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_run_stream_finish_stream_in_api_interrupt_is_deferred_closure_2(
        p0: *const __policy_storage,
        p1: *mut VariantWasmModuleObject,
    ) {
        Self::__call_func_move::<RunStreamFinishStreamInApiInterruptIsDeferredClosure_4>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_run_stream_test_destroy_during_deserialization_finish_closure(
        p0: *const __policy_storage,
        p1: *mut VariantWasmModuleObject,
    ) {
        Self::__call_func_move::<RunStreamTestDestroyDuringDeserializationFinishClosure_2>(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_140(
        this: *mut Self,
        __f: *mut ApiWasmTestWasmModuleCompilationBasicTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ApiWasmTestWasmModuleCompilationBasicTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_wasm_module_object);
        (*this).__policy = __policy::__create::<ApiWasmTestWasmModuleCompilationBasicTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut FinishModuleCompilationClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<FinishModuleCompilationClosure>()) as *mut FinishModuleCompilationClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_141(
        this: *mut Self,
        __f: *mut ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_body_closure_wasm_module_object_2);
        (*this).__policy = __policy::__create::<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        __invoke_r_void_2::<WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure, CompiledWasmModule>(func, __args);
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure>());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, GCType, GCCallbackFlags)> {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_isolate_gc_type(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_2: GCType,
        __args_3: GCCallbackFlags,
    ) {
        let func = *(*__buf).__large() as *mut GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure;
        __invoke_r_ref_void::<
            GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure,
            *mut Isolate,
            GCType,
            GCCallbackFlags,
        >(func, __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_isolate_gc_type_2(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_2: GCType,
        __args_3: GCCallbackFlags,
    ) {
        let func = *(*__buf).__large() as *mut GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2;
        __invoke_r_ref_void::<
            GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2,
            *mut Isolate,
            GCType,
            GCCallbackFlags,
        >(func, __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_isolate_gc_type_3(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_2: GCType,
        __args_3: GCCallbackFlags,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure;
        __invoke_r_ref_void::<
            GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure,
            *mut Isolate,
            GCType,
            GCCallbackFlags,
        >(func, __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_isolate_gc_type_4(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_2: GCType,
        __args_3: GCCallbackFlags,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure_2;
        __invoke_r_ref_void::<
            GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure_2,
            *mut Isolate,
            GCType,
            GCCallbackFlags,
        >(func, __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_isolate_gc_type_5(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_2: GCType,
        __args_3: GCCallbackFlags,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure;
        __invoke_r_ref_void::<
            GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure,
            *mut Isolate,
            GCType,
            GCCallbackFlags,
        >(func, __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_isolate_gc_type_6(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_2: GCType,
        __args_3: GCCallbackFlags,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure_2;
        __invoke_r_ref_void::<
            GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure_2,
            *mut Isolate,
            GCType,
            GCCallbackFlags,
        >(func, __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_144(
        this: *mut Self,
        __f: *mut GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_isolate_gc_type);
        (*this).__policy = __policy::__create::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn construct_from_test_body_closure_145(
        this: *mut Self,
        __f: *mut GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_isolate_gc_type_2);
        (*this).__policy = __policy::__create::<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn construct_from_test_body_closure_146(
        this: *mut Self,
        __f: *mut GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_isolate_gc_type_3);
        (*this).__policy = __policy::__create::<GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_147(
        this: *mut Self,
        __f: *mut GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_isolate_gc_type_4);
        (*this).__policy = __policy::__create::<GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_148(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_149(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn new_copy_151(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_242(this: *mut Self) {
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
        __invoke_r_void::<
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
        __invoke_r_void::<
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
        __invoke_r_void::<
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
        __invoke_r_void::<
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
        __invoke_r_void::<
            *mut FinishStreamWithCachedModuleBytesClosure,
            *mut ModuleCachingInterface,
            FinishStreamWithCachedModuleBytesClosure,
            *mut ModuleCachingInterface,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_150(
        this: *mut Self,
        __f: *mut ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_module_caching_interface);
        (*this).__policy = __policy::__create::<ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_run_stream_finish_stream_in_api_interrupt_is_deferred_closure_3(
        this: *mut Self,
        __f: *mut RunStreamFinishStreamInApiInterruptIsDeferredClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunStreamFinishStreamInApiInterruptIsDeferredClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_stream_finish_stream_in_api_interrupt_is_deferred_closure);
        (*this).__policy = __policy::__create::<RunStreamFinishStreamInApiInterruptIsDeferredClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_run_stream_finish_stream_in_api_interrupt_is_deferred_closure_4(
        this: *mut Self,
        __f: *mut RunStreamFinishStreamInApiInterruptIsDeferredClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunStreamFinishStreamInApiInterruptIsDeferredClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_stream_finish_stream_in_api_interrupt_is_deferred_closure_2);
        (*this).__policy = __policy::__create::<RunStreamFinishStreamInApiInterruptIsDeferredClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_run_stream_test_destroy_during_deserialization_finish_closure_2(
        this: *mut Self,
        __f: *mut RunStreamTestDestroyDuringDeserializationFinishClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunStreamTestDestroyDuringDeserializationFinishClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_stream_test_destroy_during_deserialization_finish_closure);
        (*this).__policy = __policy::__create::<RunStreamTestDestroyDuringDeserializationFinishClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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

impl __policy_func<unsafe fn(*const __policy_storage, Builtin, *mut Handle<Code>)> {
    pub unsafe fn __call_func_plain_code_assembler_tester_closure_3(
        p0: *const __policy_storage,
        p1: Builtin,
        p2: *mut Handle<Code>,
    ) {
        Self::__call_func_5::<Builtin, Handle<Code>, CodeAssemblerTesterClosure_6>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_code_assembler_tester_closure_6(
        this: *mut Self,
        __f: *mut CodeAssemblerTesterClosure_6,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CodeAssemblerTesterClosure_6>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_code_assembler_tester_closure_3);
        (*this).__policy = __policy::__create::<CodeAssemblerTesterClosure_6>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_code_assembler_tester_closure_9(
        this: *mut Self,
        __f: *mut CodeAssemblerTesterClosure_9,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CodeAssemblerTesterClosure_9>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_code_assembler_tester_closure_code_assembler_state_3);
        (*this).__policy = __policy::__create::<CodeAssemblerTesterClosure_9>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut CodeAssemblerTesterClosure_9;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<CodeAssemblerTesterClosure_9>());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> {
    #[inline]
    pub unsafe fn __call_func_test_allocation_closure_csa_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocationClosure<CSATestRunner>;
        __invoke_r_void::<
            *mut TestAllocationClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestAllocationClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_simple_add_closure_csa_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestSimpleAddClosure<CSATestRunner>;
        __invoke_r_void::<
            *mut TestSimpleAddClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestSimpleAddClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_simple_update_closure_csa_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestSimpleUpdateClosure<CSATestRunner>;
        __invoke_r_void::<
            *mut TestSimpleUpdateClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestSimpleUpdateClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_simple_delete_closure_csa_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestSimpleDeleteClosure<CSATestRunner>;
        __invoke_r_void::<
            *mut TestSimpleDeleteClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestSimpleDeleteClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_add_at_boundaries_closure_csa_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAddAtBoundariesClosure<CSATestRunner>;
        __invoke_r_void::<
            *mut TestAddAtBoundariesClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestAddAtBoundariesClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_update_at_boundaries_closure_csa_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestUpdateAtBoundariesClosure<CSATestRunner>;
        __invoke_r_void::<
            *mut TestUpdateAtBoundariesClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestUpdateAtBoundariesClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_delete_at_boundaries_closure_csa_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestDeleteAtBoundariesClosure<CSATestRunner>;
        __invoke_r_void::<
            *mut TestDeleteAtBoundariesClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestDeleteAtBoundariesClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_overwrite_present_at_boundaries_closure_csa_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TestOverwritePresentAtBoundariesClosure<CSATestRunner>;
        __invoke_r_void::<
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
        __invoke_r_void::<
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
        __invoke_r_void::<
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
        __invoke_r_void::<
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
        __invoke_r_void::<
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
        __invoke_r_void::<
            *mut SharedSwissTableTestsTestEmptyClosure_5<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            SharedSwissTableTestsTestEmptyClosure_5<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_resize1_closure_csa_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestResize1Closure<CSATestRunner>;
        __invoke_r_void::<
            *mut TestResize1Closure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestResize1Closure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_resize2_closure_csa_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestResize2Closure<CSATestRunner>;
        __invoke_r_void::<
            *mut TestResize2Closure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestResize2Closure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_at_full_capacity_closure_csa_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAtFullCapacityClosure<CSATestRunner>;
        __invoke_r_void::<
            *mut TestAtFullCapacityClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestAtFullCapacityClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_same_h2_closure_csa_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestSameH2Closure<CSATestRunner>;
        __invoke_r_void::<
            *mut TestSameH2Closure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestSameH2Closure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_re_add_same_key_closure_csa_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestReAddSameKeyClosure<CSATestRunner>;
        __invoke_r_void::<
            *mut TestReAddSameKeyClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestReAddSameKeyClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_beyond_initial_group_closure_csa_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestBeyondInitialGroupClosure<CSATestRunner>;
        __invoke_r_void::<
            *mut TestBeyondInitialGroupClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestBeyondInitialGroupClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_rehash_inplace_closure_csa_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRehashInplaceClosure<CSATestRunner>;
        __invoke_r_void::<
            *mut TestRehashInplaceClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestRehashInplaceClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_shrink_closure_csa_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestShrinkClosure<CSATestRunner>;
        __invoke_r_void::<
            *mut TestShrinkClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestShrinkClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_shrink_to_initial_closure_csa_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestShrinkToInitialClosure<CSATestRunner>;
        __invoke_r_void::<
            *mut TestShrinkToInitialClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            TestShrinkToInitialClosure<CSATestRunner>,
            *mut TestSequence<CSATestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_shrink_on_delete_closure_csa_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<CSATestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestShrinkOnDeleteClosure<CSATestRunner>;
        __invoke_r_void::<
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
        (*this).__func = Some(Self::__call_func_test_allocation_closure_csa_test_runner);
        (*this).__policy = __policy::__create::<TestAllocationClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        (*this).__func = Some(Self::__call_func_test_simple_add_closure_csa_test_runner);
        (*this).__policy = __policy::__create::<TestSimpleAddClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        (*this).__func = Some(Self::__call_func_test_simple_update_closure_csa_test_runner);
        (*this).__policy = __policy::__create::<TestSimpleUpdateClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        (*this).__func = Some(Self::__call_func_test_simple_delete_closure_csa_test_runner);
        (*this).__policy = __policy::__create::<TestSimpleDeleteClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        (*this).__func = Some(Self::__call_func_test_add_at_boundaries_closure_csa_test_runner);
        (*this).__policy = __policy::__create::<TestAddAtBoundariesClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        (*this).__func = Some(Self::__call_func_test_update_at_boundaries_closure_csa_test_runner);
        (*this).__policy = __policy::__create::<TestUpdateAtBoundariesClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        (*this).__func = Some(Self::__call_func_test_delete_at_boundaries_closure_csa_test_runner);
        (*this).__policy = __policy::__create::<TestDeleteAtBoundariesClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        (*this).__func = Some(Self::__call_func_test_overwrite_present_at_boundaries_closure_csa_test_runner);
        (*this).__policy = __policy::__create::<TestOverwritePresentAtBoundariesClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        (*this).__func = Some(Self::__call_func_test_resize1_closure_csa_test_runner);
        (*this).__policy = __policy::__create::<TestResize1Closure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        (*this).__func = Some(Self::__call_func_test_resize2_closure_csa_test_runner);
        (*this).__policy = __policy::__create::<TestResize2Closure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        (*this).__func = Some(Self::__call_func_test_at_full_capacity_closure_csa_test_runner);
        (*this).__policy = __policy::__create::<TestAtFullCapacityClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        (*this).__func = Some(Self::__call_func_test_same_h2_closure_csa_test_runner);
        (*this).__policy = __policy::__create::<TestSameH2Closure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        (*this).__func = Some(Self::__call_func_test_re_add_same_key_closure_csa_test_runner);
        (*this).__policy = __policy::__create::<TestReAddSameKeyClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        (*this).__func = Some(Self::__call_func_test_beyond_initial_group_closure_csa_test_runner);
        (*this).__policy = __policy::__create::<TestBeyondInitialGroupClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        (*this).__func = Some(Self::__call_func_test_rehash_inplace_closure_csa_test_runner);
        (*this).__policy = __policy::__create::<TestRehashInplaceClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        (*this).__func = Some(Self::__call_func_test_shrink_closure_csa_test_runner);
        (*this).__policy = __policy::__create::<TestShrinkClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        (*this).__func = Some(Self::__call_func_test_shrink_to_initial_closure_csa_test_runner);
        (*this).__policy = __policy::__create::<TestShrinkToInitialClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        (*this).__func = Some(Self::__call_func_test_shrink_on_delete_closure_csa_test_runner);
        (*this).__policy = __policy::__create::<TestShrinkOnDeleteClosure<CSATestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestShrinkOnDeleteClosure<CSATestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestShrinkOnDeleteClosure<CSATestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn new_copy_167(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_293(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> {
    #[inline]
    pub unsafe fn __call_func_test_allocation_closure_runtime_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocationClosure<RuntimeTestRunner>;
        __invoke_r_void::<
            *mut TestAllocationClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestAllocationClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_simple_add_closure_runtime_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestSimpleAddClosure<RuntimeTestRunner>;
        __invoke_r_void::<
            *mut TestSimpleAddClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestSimpleAddClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_simple_update_closure_runtime_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestSimpleUpdateClosure<RuntimeTestRunner>;
        __invoke_r_void::<
            *mut TestSimpleUpdateClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestSimpleUpdateClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_simple_delete_closure_runtime_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestSimpleDeleteClosure<RuntimeTestRunner>;
        __invoke_r_void::<
            *mut TestSimpleDeleteClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestSimpleDeleteClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_add_at_boundaries_closure_runtime_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAddAtBoundariesClosure<RuntimeTestRunner>;
        __invoke_r_void::<
            *mut TestAddAtBoundariesClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestAddAtBoundariesClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_update_at_boundaries_closure_runtime_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TestUpdateAtBoundariesClosure<RuntimeTestRunner>;
        __invoke_r_void::<
            *mut TestUpdateAtBoundariesClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestUpdateAtBoundariesClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_delete_at_boundaries_closure_runtime_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TestDeleteAtBoundariesClosure<RuntimeTestRunner>;
        __invoke_r_void::<
            *mut TestDeleteAtBoundariesClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestDeleteAtBoundariesClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_overwrite_present_at_boundaries_closure_runtime_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>;
        __invoke_r_void::<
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
        __invoke_r_void::<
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
        __invoke_r_void::<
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
        __invoke_r_void::<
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
        __invoke_r_void::<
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
        __invoke_r_void::<
            *mut SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_resize1_closure_runtime_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestResize1Closure<RuntimeTestRunner>;
        __invoke_r_void::<
            *mut TestResize1Closure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestResize1Closure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_resize2_closure_runtime_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestResize2Closure<RuntimeTestRunner>;
        __invoke_r_void::<
            *mut TestResize2Closure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestResize2Closure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_at_full_capacity_closure_runtime_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAtFullCapacityClosure<RuntimeTestRunner>;
        __invoke_r_void::<
            *mut TestAtFullCapacityClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestAtFullCapacityClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_same_h2_closure_runtime_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestSameH2Closure<RuntimeTestRunner>;
        __invoke_r_void::<
            *mut TestSameH2Closure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestSameH2Closure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_re_add_same_key_closure_runtime_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestReAddSameKeyClosure<RuntimeTestRunner>;
        __invoke_r_void::<
            *mut TestReAddSameKeyClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestReAddSameKeyClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_beyond_initial_group_closure_runtime_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TestBeyondInitialGroupClosure<RuntimeTestRunner>;
        __invoke_r_void::<
            *mut TestBeyondInitialGroupClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestBeyondInitialGroupClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_rehash_inplace_closure_runtime_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRehashInplaceClosure<RuntimeTestRunner>;
        __invoke_r_void::<
            *mut TestRehashInplaceClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestRehashInplaceClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_shrink_closure_runtime_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestShrinkClosure<RuntimeTestRunner>;
        __invoke_r_void::<
            *mut TestShrinkClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestShrinkClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_shrink_to_initial_closure_runtime_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestShrinkToInitialClosure<RuntimeTestRunner>;
        __invoke_r_void::<
            *mut TestShrinkToInitialClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestShrinkToInitialClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_shrink_on_delete_closure_runtime_test_runner(
        __buf: *const __policy_storage,
        __args: *mut TestSequence<RuntimeTestRunner>,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestShrinkOnDeleteClosure<RuntimeTestRunner>;
        __invoke_r_void::<
            *mut TestShrinkOnDeleteClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            TestShrinkOnDeleteClosure<RuntimeTestRunner>,
            *mut TestSequence<RuntimeTestRunner>,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_test_allocation_closure_2(
        this: *mut Self,
        __f: *mut TestAllocationClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestAllocationClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_allocation_closure_runtime_test_runner);
        (*this).__policy = __policy::__create::<TestAllocationClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestAllocationClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestAllocationClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_simple_add_closure_2(
        this: *mut Self,
        __f: *mut TestSimpleAddClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestSimpleAddClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_simple_add_closure_runtime_test_runner);
        (*this).__policy = __policy::__create::<TestSimpleAddClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestSimpleAddClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestSimpleAddClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_simple_update_closure_2(
        this: *mut Self,
        __f: *mut TestSimpleUpdateClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestSimpleUpdateClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_simple_update_closure_runtime_test_runner);
        (*this).__policy = __policy::__create::<TestSimpleUpdateClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestSimpleUpdateClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestSimpleUpdateClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_simple_delete_closure_2(
        this: *mut Self,
        __f: *mut TestSimpleDeleteClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestSimpleDeleteClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_simple_delete_closure_runtime_test_runner);
        (*this).__policy = __policy::__create::<TestSimpleDeleteClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestSimpleDeleteClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestSimpleDeleteClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_add_at_boundaries_closure_2(
        this: *mut Self,
        __f: *mut TestAddAtBoundariesClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestAddAtBoundariesClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_add_at_boundaries_closure_runtime_test_runner);
        (*this).__policy = __policy::__create::<TestAddAtBoundariesClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestAddAtBoundariesClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestAddAtBoundariesClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_update_at_boundaries_closure_2(
        this: *mut Self,
        __f: *mut TestUpdateAtBoundariesClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestUpdateAtBoundariesClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_update_at_boundaries_closure_runtime_test_runner);
        (*this).__policy = __policy::__create::<TestUpdateAtBoundariesClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestUpdateAtBoundariesClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestUpdateAtBoundariesClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_delete_at_boundaries_closure_2(
        this: *mut Self,
        __f: *mut TestDeleteAtBoundariesClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestDeleteAtBoundariesClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_delete_at_boundaries_closure_runtime_test_runner);
        (*this).__policy = __policy::__create::<TestDeleteAtBoundariesClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_overwrite_present_at_boundaries_closure_2(
        this: *mut Self,
        __f: *mut TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_overwrite_present_at_boundaries_closure_runtime_test_runner);
        (*this).__policy = __policy::__create::<TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_6(
        this: *mut Self,
        __f: *mut SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_empty_closure_runtime_test_runner);
        (*this).__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_7(
        this: *mut Self,
        __f: *mut SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_empty_closure_runtime_test_runner_2);
        (*this).__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_8(
        this: *mut Self,
        __f: *mut SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_empty_closure_runtime_test_runner_3);
        (*this).__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_9(
        this: *mut Self,
        __f: *mut SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_empty_closure_runtime_test_runner_4);
        (*this).__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_empty_closure_10(
        this: *mut Self,
        __f: *mut SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_empty_closure_runtime_test_runner_5);
        (*this).__policy = __policy::__create::<SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_resize1_closure_2(
        this: *mut Self,
        __f: *mut TestResize1Closure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestResize1Closure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_resize1_closure_runtime_test_runner);
        (*this).__policy = __policy::__create::<TestResize1Closure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestResize1Closure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestResize1Closure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_resize2_closure_2(
        this: *mut Self,
        __f: *mut TestResize2Closure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestResize2Closure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_resize2_closure_runtime_test_runner);
        (*this).__policy = __policy::__create::<TestResize2Closure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestResize2Closure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestResize2Closure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_at_full_capacity_closure_2(
        this: *mut Self,
        __f: *mut TestAtFullCapacityClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestAtFullCapacityClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_at_full_capacity_closure_runtime_test_runner);
        (*this).__policy = __policy::__create::<TestAtFullCapacityClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestAtFullCapacityClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestAtFullCapacityClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_same_h2_closure_2(
        this: *mut Self,
        __f: *mut TestSameH2Closure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestSameH2Closure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_same_h2_closure_runtime_test_runner);
        (*this).__policy = __policy::__create::<TestSameH2Closure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_re_add_same_key_closure_2(
        this: *mut Self,
        __f: *mut TestReAddSameKeyClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestReAddSameKeyClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_re_add_same_key_closure_runtime_test_runner);
        (*this).__policy = __policy::__create::<TestReAddSameKeyClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestReAddSameKeyClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestReAddSameKeyClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_beyond_initial_group_closure_2(
        this: *mut Self,
        __f: *mut TestBeyondInitialGroupClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestBeyondInitialGroupClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_beyond_initial_group_closure_runtime_test_runner);
        (*this).__policy = __policy::__create::<TestBeyondInitialGroupClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestBeyondInitialGroupClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestBeyondInitialGroupClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_rehash_inplace_closure_2(
        this: *mut Self,
        __f: *mut TestRehashInplaceClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestRehashInplaceClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_rehash_inplace_closure_runtime_test_runner);
        (*this).__policy = __policy::__create::<TestRehashInplaceClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestRehashInplaceClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestRehashInplaceClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_shrink_closure_2(
        this: *mut Self,
        __f: *mut TestShrinkClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestShrinkClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_shrink_closure_runtime_test_runner);
        (*this).__policy = __policy::__create::<TestShrinkClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestShrinkClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestShrinkClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_shrink_to_initial_closure_2(
        this: *mut Self,
        __f: *mut TestShrinkToInitialClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestShrinkToInitialClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_shrink_to_initial_closure_runtime_test_runner);
        (*this).__policy = __policy::__create::<TestShrinkToInitialClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestShrinkToInitialClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestShrinkToInitialClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_shrink_on_delete_closure_2(
        this: *mut Self,
        __f: *mut TestShrinkOnDeleteClosure<RuntimeTestRunner>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestShrinkOnDeleteClosure<RuntimeTestRunner>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_shrink_on_delete_closure_runtime_test_runner);
        (*this).__policy = __policy::__create::<TestShrinkOnDeleteClosure<RuntimeTestRunner>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestShrinkOnDeleteClosure<RuntimeTestRunner>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestShrinkOnDeleteClosure<RuntimeTestRunner>>());
        }
    }

    #[inline]
    pub unsafe fn new_copy_168(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_294(this: *mut Self) {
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
        __invoke_r_void_2::<LanguageServerMessageGotoDefinitionTestTestBodyClosure, JsonValue>(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_json_value_2(__buf: *const __policy_storage, __args: *mut JsonValue) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LanguageServerMessageGotoDefinitionTestTestBodyClosure_2;
        __invoke_r_void_2::<LanguageServerMessageGotoDefinitionTestTestBodyClosure_2, JsonValue>(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_json_value_3(__buf: *const __policy_storage, __args: *mut JsonValue) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure;
        __invoke_r_void_2::<LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure, JsonValue>(
            func, __args,
        );
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_json_value_4(__buf: *const __policy_storage, __args: *mut JsonValue) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure;
        __invoke_r_void_2::<LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure, JsonValue>(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_json_value_5(__buf: *const __policy_storage, __args: *mut JsonValue) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure;
        __invoke_r_void_2::<LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure, JsonValue>(
            func, __args,
        );
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_json_value_6(__buf: *const __policy_storage, __args: *mut JsonValue) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure;
        __invoke_r_void_2::<LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure, JsonValue>(
            func, __args,
        );
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_json_value_7(__buf: *const __policy_storage, __args: *mut JsonValue) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LanguageServerMessageInitializeRequestTestTestBodyClosure;
        __invoke_r_void_2::<LanguageServerMessageInitializeRequestTestTestBodyClosure, JsonValue>(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_json_value_8(__buf: *const __policy_storage, __args: *mut JsonValue) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure;
        __invoke_r_void_2::<
            LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure,
            JsonValue,
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_body_closure_json_value_9(__buf: *const __policy_storage, __args: *mut JsonValue) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure;
        __invoke_r_void_2::<LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure, JsonValue>(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_151(
        this: *mut Self,
        __f: *mut LanguageServerMessageGotoDefinitionTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LanguageServerMessageGotoDefinitionTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_json_value);
        (*this).__policy = __policy::__create::<LanguageServerMessageGotoDefinitionTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_152(
        this: *mut Self,
        __f: *mut LanguageServerMessageGotoDefinitionTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LanguageServerMessageGotoDefinitionTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_json_value_2);
        (*this).__policy = __policy::__create::<LanguageServerMessageGotoDefinitionTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_153(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_154(
        this: *mut Self,
        __f: *mut LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_json_value_4);
        (*this).__policy = __policy::__create::<LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_155(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small
                as *mut LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_156(
        this: *mut Self,
        __f: *mut LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_json_value_6);
        (*this).__policy = __policy::__create::<LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_157(
        this: *mut Self,
        __f: *mut LanguageServerMessageInitializeRequestTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LanguageServerMessageInitializeRequestTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_json_value_7);
        (*this).__policy = __policy::__create::<LanguageServerMessageInitializeRequestTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn construct_from_test_body_closure_158(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure>()) as *mut LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_159(
        this: *mut Self,
        __f: *mut LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_json_value_9);
        (*this).__policy = __policy::__create::<LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        __invoke_r_void::<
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
        __invoke_r_void::<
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
        __invoke_r_void::<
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
        __invoke_r_void::<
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
        __invoke_r_void::<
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
        __invoke_r_void::<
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
        __invoke_r_void::<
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
        __invoke_r_void::<
            *mut WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2,
            *mut NewIsolateScope,
            WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2,
            *mut NewIsolateScope,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_160(
        this: *mut Self,
        __f: *mut WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_new_isolate_scope);
        (*this).__policy = __policy::__create::<WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_161(
        this: *mut Self,
        __f: *mut WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_new_isolate_scope_2);
        (*this).__policy = __policy::__create::<WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure_2;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_162(
        this: *mut Self,
        __f: *mut WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_new_isolate_scope_3);
        (*this).__policy = __policy::__create::<WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_163(
        this: *mut Self,
        __f: *mut WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_new_isolate_scope_4);
        (*this).__policy = __policy::__create::<WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure_2;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_164(
        this: *mut Self,
        __f: *mut WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_new_isolate_scope_5);
        (*this).__policy = __policy::__create::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn construct_from_test_body_closure_165(
        this: *mut Self,
        __f: *mut WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_new_isolate_scope_6);
        (*this).__policy = __policy::__create::<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn construct_from_test_body_closure_166(
        this: *mut Self,
        __f: *mut WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_new_isolate_scope_7);
        (*this).__policy = __policy::__create::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn construct_from_test_body_closure_167(
        this: *mut Self,
        __f: *mut WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_new_isolate_scope_8);
        (*this).__policy = __policy::__create::<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn new_copy_171(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_297(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut rt::c_void, *mut string_view)> {
    pub unsafe fn __call_func_plain_test_body_closure_void(
        p0: *const __policy_storage,
        p1: *mut rt::c_void,
        p2: *mut string_view,
    ) {
        Self::__call_func_5::<
            *mut rt::c_void,
            string_view,
            IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure_2,
        >(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_168(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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

impl __policy_func<unsafe fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void> {
    pub unsafe fn __call_func_plain_test_body_closure_str(
        p0: *const __policy_storage,
        p1: *const i8,
        p2: i32,
    ) -> *mut rt::c_void {
        Self::__call_func_4::<
            *const i8,
            CrashKeySize,
            *mut rt::c_void,
            IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure,
        >(p0, p1, CrashKeySize::from_raw(p2))
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_169(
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
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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

impl __policy_func<unsafe fn(*const __policy_storage, usize) -> *mut rt::c_void> {
    #[inline]
    pub unsafe fn __call_func_test_body_closure_usize_3(
        __buf: *const __policy_storage,
        __args: usize,
    ) -> *mut rt::c_void {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure;
        crate::test_::unittests::copies::lib::type_traits::__invoke_r_void(func, __args)
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_170(
        this: *mut Self,
        __f: *mut TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_body_closure_usize_3);
        (*this).__policy = __policy::__create::<TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure>());
        }
    }
}

impl __policy_func_5 {
    #[inline]
    pub unsafe fn new_copy_7(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_17(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> *const i8> {
    #[inline]
    pub unsafe fn new_copy_9(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_24(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> optional<EmbedderStackState>> {
    #[inline]
    pub unsafe fn new_copy_20(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_43(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> optional<i32>> {
    #[inline]
    pub unsafe fn new_copy_21(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_44(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, i32)> {
    #[inline]
    pub unsafe fn new_copy_141(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_227(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn call_embedder_stack_state(this: *const Self, __args: EmbedderStackState) {
        rt::known((*this).__func)(&raw const (*this).__buf, __args as i32);
    }
}

impl __policy_func_101 {
    #[inline]
    pub unsafe fn new_copy_145(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_235(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_103 {
    #[inline]
    pub unsafe fn new_copy_147(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_237(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut Node, u32)> {
    #[inline]
    pub unsafe fn new_copy_163(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_288(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl function<*mut vector<i32, allocator<i32>>> {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn new_fn() -> Self { Self { __f: __policy_func_15::new_80() } }

    #[inline]
    pub unsafe fn new_copy_fn(other: *const Self) -> Self {
        Self { __f: __policy_func_15::new_copy_92(&raw const (*other).__f) }
    }

    #[inline]
    pub unsafe fn new_move_fn(other: *mut Self) -> Self {
        Self { __f: __policy_func_15::new_move_76(&raw mut (*other).__f) }
    }

    #[inline]
    pub unsafe fn assign_mutrtcvoid_fn(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        __policy_func_15::assign_72(&raw mut (*this).__f, std::ptr::null_mut::<rt::c_void>());
        this
    }

    #[inline]
    pub unsafe fn destroy_fn(this: *mut Self) { __policy_func_15::destroy_119(&raw mut (*this).__f); }
}

impl function<*mut vector<u32, allocator<u32>>> {
    #[inline]
    pub unsafe fn new_fn() -> Self { Self { __f: __policy_func_39::new_83() } }

    #[inline]
    pub unsafe fn new_fn_2() -> Self { Self { __f: __policy_func_39::new_86() } }

    #[inline]
    pub unsafe fn new_copy_fn(other: *const Self) -> Self {
        Self { __f: __policy_func_39::new_copy_95(&raw const (*other).__f) }
    }

    #[inline]
    pub unsafe fn new_copy_fn_2(other: *const Self) -> Self {
        Self { __f: __policy_func_39::new_copy_98(&raw const (*other).__f) }
    }

    #[inline]
    pub unsafe fn new_move_fn(other: *mut Self) -> Self {
        Self { __f: __policy_func_39::new_move_79(&raw mut (*other).__f) }
    }

    #[inline]
    pub unsafe fn new_move_fn_2(other: *mut Self) -> Self {
        Self { __f: __policy_func_39::new_move_82(&raw mut (*other).__f) }
    }

    #[inline]
    pub unsafe fn assign_mutrtcvoid_fn(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        __policy_func_39::assign_75(&raw mut (*this).__f, std::ptr::null_mut::<rt::c_void>());
        this
    }

    #[inline]
    pub unsafe fn assign_mutrtcvoid_fn_2(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        __policy_func_39::assign_78(&raw mut (*this).__f, std::ptr::null_mut::<rt::c_void>());
        this
    }

    #[inline]
    pub unsafe fn destroy_fn(this: *mut Self) { __policy_func_39::destroy_122(&raw mut (*this).__f); }

    #[inline]
    pub unsafe fn destroy_fn_2(this: *mut Self) { __policy_func_39::destroy_125(&raw mut (*this).__f); }
}

impl function_6 {
    #[inline]
    pub unsafe fn from_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __f: __policy_func::<unsafe fn(*const __policy_storage)>::new_117() }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __f: *mut Self) -> *mut Self {
        __policy_func::<unsafe fn(*const __policy_storage)>::assign_move_fn_3(
            &raw mut (*this).__f,
            &raw mut (*__f).__f,
        );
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
    pub unsafe fn assign_move_action_adaptor(this: *mut Self, __f: *mut ActionAdaptor<Self>) -> *mut Self {
        {
            rt::temp!(t, Self);
            Self::construct_2::<ActionAdaptor<Self>>(t.p(), ActionAdaptor::<Self>::new_move(__f));
            Self::swap(t.live(), this);
        }
        this
    }
}

impl function_28 {
    #[inline]
    pub unsafe fn from_mutrtcvoid(p1: *mut rt::c_void) -> Self { Self { __f: __policy_func_100::new_122() } }
}

impl function_4<*const i8, i32, *mut rt::c_void> {
    #[inline]
    pub unsafe fn from_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __f: __policy_func::<unsafe fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void>::new_138() }
    }
}

impl function_11<i32> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { __f: __policy_func_7::new_copy_13(&raw const (*other).__f) }
    }

    /// function invocation:
    #[inline]
    pub unsafe fn call(this: *const Self, __args: i32, __args_2: isize, __args_3: f32, __args_4: f64) -> f64 {
        __policy_func_7::call_move_move_move(&raw const (*this).__f, __args, __args_2, __args_3, __args_4)
    }
}

impl function<*const __policy_storage, i32> {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: EmbedderStackState) {
        __policy_func::<unsafe fn(*const __policy_storage, i32)>::call_embedder_stack_state(
            &raw const (*this).__f,
            __args,
        );
    }
}

impl function<*const __policy_storage, *mut shared_ptr<NativeModule>> {
    #[inline]
    pub unsafe fn call_native_module(this: *const Self, mut __args: shared_ptr<NativeModule>) {
        let _args = rt::guard(&raw mut __args);
        __policy_func::<unsafe fn(*const __policy_storage, *mut shared_ptr<NativeModule>)>::call_4(
            &raw const (*this).__f,
            &raw mut __args,
        );
    }
}

impl function_31 {
    #[inline]
    pub unsafe fn call_task(
        this: *const Self,
        mut __args: unique_ptr<Task, default_delete<Task>>,
        __args_2: f64,
        __args_3: *const SourceLocation,
    ) {
        let _args = rt::guard(&raw mut __args);
        __policy_func_103::call_move_3(&raw const (*this).__f, &raw mut __args, __args_2, __args_3);
    }
}

impl rt::Destroy for function<*const __policy_storage, *const Graph> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *const Graph>) {
        function::<*const __policy_storage, *const Graph>::destroy(this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut shared_ptr<NativeModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut shared_ptr<NativeModule>>) {
        function::<*const __policy_storage, *mut shared_ptr<NativeModule>>::destroy(this)
    }
}

impl rt::Destroy for function<*const __policy_storage, usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, usize>) {
        function::<*const __policy_storage, usize>::destroy(this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut TestSequence<CSATestRunner>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut TestSequence<CSATestRunner>>) {
        function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::destroy(this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>) {
        function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::destroy(this)
    }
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
    pub unsafe fn assign(this: *mut Self, other: Self) -> *mut Self { this }
}

impl hash<i32> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: Self) -> *mut Self {
        __hash_impl::<i32>::assign(
            this as *mut __hash_impl<i32>,
            __hash_impl::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        this
    }
}

#[inline]
pub unsafe fn invoke_execute_while_parked_closure(
    __f: *mut ExecuteWhileParkedClosure<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>,
) {
    __invoke_execute_while_parked_closure(__f);
}

#[inline]
pub unsafe fn invoke_execute_main_thread_while_parked_closure(
    __f: *mut ExecuteMainThreadWhileParkedClosure<
        ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure,
    >,
) {
    __invoke_execute_main_thread_while_parked_closure(__f);
}

#[inline]
pub unsafe fn invoke_invoke_mock_closure(
    __f: *mut FuzzingBitGenInvokeMockClosure,
    __args: FastTypeIdType,
    __args_2: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
) {
    __invoke_fast_type_id_type(__f, __args, __args_2);
}

#[inline]
pub unsafe fn invoke_list_registered_tests_closure(__f: *mut ListRegisteredTestsClosure, __args: *mut FuzzTest) {
    __invoke_fuzz_test(__f, __args);
}

#[inline]
pub unsafe fn invoke_for_each_input_closure(
    ret: *mut Status,
    __f: *mut ForEachInputClosure,
    __args: string_view,
    __args_2: optional<i32>,
    __args_3: *mut string,
) {
    __invoke_string_view_for_each_input_closure(ret, __f, __args, __args_2, __args_3);
}

#[inline]
pub unsafe fn invoke_run_command_closure(__f: *mut RunCommandClosure) -> bool {
    __invoke_2::<RunCommandClosure, bool, 0, (), ()>(__f)
}

#[inline]
pub unsafe fn invoke_fn_any_invocable(__f: *const AnyInvocable_2, __args: string_view, __args_2: Span<string>) {
    __invoke_string_view_fn(__f, __args, __args_2);
}

#[inline]
pub unsafe fn invoke_member_bind_front_t(
    __f: *mut __bind_front_t<*mut FuzzTestFuzzerImpl, TupleMemberPtr<*mut FuzzTestFuzzerImpl>>,
    __args: string_view,
    __args_2: optional<i32>,
    __args_3: *mut FuzzTestFuzzerImplInput,
) {
    __invoke_string_view_member(__f, __args, __args_2, __args_3);
}

#[inline]
pub unsafe fn invoke_fn_ref(
    __f: Option<unsafe fn(u32, u32) -> Float32>,
    __args: Float32,
    __args_2: Float32,
) -> Float32 {
    __invoke_16::<u32, u32, Float32, Float32, Float32>(__f, __args, __args_2)
}

#[inline]
pub unsafe fn invoke_member_ref(
    __f: *mut rt::MemberFn,
    __args: *mut FuzzTestFuzzerImpl,
    __args_2: string_view,
    __args_3: optional<i32>,
    __args_4: *mut FuzzTestFuzzerImplInput,
) {
    __invoke_fuzz_test_fuzzer_impl(__f, __args, __args_2, __args_3, __args_4);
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

impl equal_to<FastTypeIdType> {
    #[inline]
    pub unsafe fn call(self, __x: FastTypeIdType, __y: FastTypeIdType) -> bool { eq(__x, __y) }
}

impl equal_to<f64> {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> bool { __x == __y }
}

impl equal_to<f32> {
    #[inline]
    pub unsafe fn call(self, __x: f32, __y: f32) -> bool { __x == __y }
}

impl EqualToU8 {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const DictionaryEntry<vector<u8, allocator<u8>>>,
        __y: *const DictionaryEntry<vector<u8, allocator<u8>>>,
    ) -> bool {
        eq_u8(__x, __y)
    }
}

impl equal_to<i64> {
    #[inline]
    pub unsafe fn call(self, __x: i64, __y: i64) -> bool { __x == __y }
}

impl equal_to<i16> {
    #[inline]
    pub unsafe fn call(self, __x: i16, __y: i16) -> bool { __x == __y }
}

impl equal_to<i8> {
    #[inline]
    pub unsafe fn call(self, __x: i8, __y: i8) -> bool { __x == __y }
}

impl equal_to<u64> {
    #[inline]
    pub unsafe fn call(self, __x: u64, __y: u64) -> bool { __x == __y }
}

impl equal_to<SnapshotScopeId> {
    #[inline]
    pub unsafe fn call(self, __x: SnapshotScopeId, __y: SnapshotScopeId) -> bool { __x.eq(__y) }
}

impl equal_to<InlineCacheState> {
    #[inline]
    pub unsafe fn call(self, __x: InlineCacheState, __y: InlineCacheState) -> bool { __x == __y }
}

impl equal_to<ScriptType> {
    #[inline]
    pub unsafe fn call(self, __x: ScriptType, __y: ScriptType) -> bool { __x == __y }
}

impl equal_to<CanonicalTypeIndex> {
    #[inline]
    pub unsafe fn call(self, __x: CanonicalTypeIndex, __y: CanonicalTypeIndex) -> bool { __x.eq(__y) }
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
    pub unsafe fn call_u32_u32(self, __t: u32, __u: u32) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_u32_usize(self, __t: usize, __u: u32) -> bool { __t == __u as usize }

    #[inline]
    pub unsafe fn call_usize(self, __t: usize, __u: usize) -> bool { __t == __u }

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
    pub unsafe fn call_external_reference(self, __t: ExternalReference, __u: ExternalReference) -> bool {
        external_reference::eq(__t, __u)
    }

    #[inline]
    pub unsafe fn call_heap_object(self, __t: Handle<HeapObject>, __u: Handle<HeapObject>) -> bool {
        node_test_utils::eq(
            &DirectHandle::<HeapObject>::from_handle(__t),
            &DirectHandle::<HeapObject>::from_handle(__u),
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
    pub unsafe fn call_field_access(self, __t: *const FieldAccess, __u: *const FieldAccess) -> bool {
        eq_field_access(__t, __u)
    }

    #[inline]
    pub unsafe fn call_number_operation_hint(self, __t: NumberOperationHint, __u: NumberOperationHint) -> bool {
        __t == __u
    }

    #[inline]
    pub unsafe fn call_store_representation(self, __t: StoreRepresentation, __u: StoreRepresentation) -> bool {
        eq_store_representation(__t, __u)
    }

    #[inline]
    pub unsafe fn call_mutrtcvoid(self, __t: *mut Node, __u: *const *mut rt::c_void) -> bool { __t.is_null() }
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

impl __perfect_forward_impl<*mut FuzzTestFuzzerImpl, TupleMemberPtr<*mut FuzzTestFuzzerImpl>> {
    #[inline]
    pub unsafe fn call_with_2_args(
        this: *mut Self,
        __args: string_view,
        __args_2: optional<i32>,
        __args_3: *mut FuzzTestFuzzerImplInput,
    ) {
        rt::zeroed!(__bind_front_op).call_fuzz_test_fuzzer_impl(
            get_mut_fuzz_test_fuzzer_impl_0(&raw mut (*this).__bound_args),
            *get_mut_fuzz_test_fuzzer_impl_1(&raw mut (*this).__bound_args),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __perfect_forward_impl<*mut RuntimeWatchdog, TupleMemberPtr<*mut RuntimeWatchdog>> {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        rt::zeroed!(__bind_front_op).call_runtime_watchdog(
            get_member_0(&raw mut (*this).__bound_args),
            *get_member_1(&raw mut (*this).__bound_args),
        );
    }
}
