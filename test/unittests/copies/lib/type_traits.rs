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
// From third_party/libc++/src/include/__type_traits/invoke.h, third_party/libc++/src/include/__type_traits/is_same.h

use crate::experimental::fuzztests::modules_fuzztest::{DefaultExportKind, OpKind, ThenSettleKind};
use crate::include::v8_callbacks::{GCCallbackFlags, GCType};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::include::v8_wasm::CompiledWasmModule;
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::absl::functional::any_invocable::AnyInvocable_2;
use crate::lib::absl::functional::internal::any_invocable::{Impl_2, TypeErasedState};
use crate::lib::absl::strings::str_format::FormatRawSink;
use crate::lib::absl::types::span::Span;
use crate::lib::array::array;
use crate::lib::functional::{__bind_front_t, function_3, function_6};
use crate::lib::memory::{allocator, shared_ptr};
use crate::lib::optional::{
    OptionalI32Array, OptionalI32Tuple, OptionalI32TupleBool, OptionalI32TupleU8, OptionalStringBasicString,
    OptionalStringTupleI8, OptionalU32Tuple, OptionalU8Vector, optional_2, optional_3,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeVariantList, TupleI32I32U8,
    TupleI32I32U8Allocator, TupleU8ListU8, TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, tuple,
    tuple_13, tuple_1_2,
};
use crate::lib::type_traits::__invoke_void_return_wrapper;
use crate::lib::utility::pair;
use crate::lib::variant::{GenericConstructClosureCopyableAnyList, GenericConstructClosureCopyableAnyTuple, __alt};
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::tnode::{BoolT, TNode};
use crate::src::common::simd128::Simd128;
use crate::src::compiler::backend::instruction::LocationOperand;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObserverObservation, ObservableNodeState};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{V, Word32};
use crate::src::handles::handles::Handle_2;
use crate::src::objects::code::Code;
use crate::src::torque::ls::json::JsonValue;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::zone::zone::Zone;
use crate::test_::common::code_assembler_tester::{CodeAssemblerTesterClosure_3, CodeAssemblerTesterClosure_6};
use crate::test_::unittests::api::api_wasm_unittest::{
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4,
    WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure,
};
use crate::test_::unittests::api::gc_callbacks_unittest::{
    GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure,
    GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2,
};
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
use crate::test_::unittests::copies::lib::algorithm::GenerateClosure;
use crate::test_::unittests::copies::lib::tuple::TupleStringBasicStringI8;
use crate::test_::unittests::copies::src::codegen::code_stub_assembler::{
    LogicalAnyClosure, LogicalAnyClosureBoolT, LogicalAnyClosureTestBodyClosure,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplInitClosureSimd128Array, AggregateOfImplInitClosureThenExportSpec,
    AggregateOfImplInitClosureU8InRangeImpl, AggregateOfImplInitClosureWasmOpcodeElementOfImpl,
    AggregateOfImplU8InRangeImplU8,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplI32, OneOfImplU32,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode, AggregatePrinterPrintCorpusValueClosureU8,
    AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl,
};
use crate::test_::unittests::execution::microtask_queue_unittest::{
    MicrotaskQueueTestBufferGrowthTestTestBodyClosure, MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2,
    MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3, MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure,
    MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure, MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure,
};
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure,
    ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2,
};
use crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::{
    CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure,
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
};
use crate::test_::unittests::libsampler::signals_and_mutexes_unittest::{
    SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure, SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2,
};
use crate::test_::unittests::objects::value_serializer_unittest::{
    ValueSerializerTestWithHostObjectClosure, ValueSerializerTestWithHostObjectClosure_2,
    ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4,
    ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4,
    ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2,
    ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure,
};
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
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::ArbitraryFloat32Closure_2;
use crate::test_::unittests::wasm::run_wasm_simd_unittest::RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure;
use crate::test_::unittests::wasm::run_wasm_unittest::{
    RunWasmI32DivUOnDifferentRegistersClosure, RunWasmI32RemUOnDifferentRegistersClosure,
    RunWasmI32ShrUOnDifferentRegistersClosure, RunWasmI64DivUOnDifferentRegistersClosure,
    RunWasmI64RemUOnDifferentRegistersClosure, RunWasmI64ShrUOnDifferentRegistersClosure,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitrarySimdClosure_2, Closure, FuzzBinopOp, SimdCrossCompilerDeterminismTest,
};
use crate::test_::unittests::wasm::streaming_compilation_unittest::{
    RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure,
    RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure,
};
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::{
    NewIsolateScope, WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure,
    WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2,
    WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure,
    WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2,
};
use crate::test_::unittests::wasm::wasm_simd_utils::TSSimd256VerifyScopeClosure;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::fuzzing_bit_gen::InvokeMockClosure;
use crate::third_party::fuzztest::src::fuzztest::init_fuzztest::{ListRegisteredTestsClosure, RunSpecifiedFuzzTestClosure};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplInitClosureThenSettleKind, AggregateOfImplSimd128, AggregateOfImplSimd128DomainSimd128Domain,
    AggregateOfImplU8ArbitraryImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{ArbitraryImpl, ArbitraryImplBool};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplStmtSpec,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{
    ASTNode, GroupElementByASTTypeClosure, NodeCountClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplInitClosureU32, MapImplInitClosureU8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{NextStateClosure, StateTransition};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::VariantOfImplFunctionType;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{
    FixtureDriverTestClosure, FixtureDriverTestClosure_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::fuzztest::src::fuzztest::internal::googletest_adaptor::{
    GTestTestAdaptorTestBodyClosure, RegisterFuzzTestsAsGoogleTestsClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::register_absl_fuzzing_mocks::ImplBernoulli;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    ForEachInputClosure, FuzzTest, FuzzTestFuzzerImpl, FuzzTestFuzzerImplInput, HandleCrashClosure,
    MinimizeCorpusIfInMinimizationModeClosure, OldSignalHandler, PopulateFromSeedsClosure,
    ReadReproducerToMinimizeClosure, RunInFuzzingModeClosure, RunInUnitTestModeClosure, RunOneInputClosure,
    RuntimeClosure, RuntimeWatchdog, TryReadCorpusFromFilesClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{
    FromCorpusClosure, IRObject, IRObjectToCorpusClosure,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    OnceImpl, ReturnActionImpl, StdFunctionAdaptor,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ActionAdaptor;
use crate::third_party::re2::src::re2::regexp::Regexp;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __invoke_logical_any_closure_2(__args: Ptr<LogicalAnyClosureBoolT>) -> TNode<BoolT> { __args.call() }

#[inline]
pub unsafe fn __invoke_logical_any_closure(__args: Ptr<LogicalAnyClosure>) -> TNode<BoolT> { __args.call() }

#[inline]
pub unsafe fn __invoke_logical_any_closure_3(__args: Ptr<LogicalAnyClosureTestBodyClosure>) -> TNode<BoolT> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_code_assembler_tester_closure_builtin(
    __args: Ptr<CodeAssemblerTesterClosure_6>,
    __args_2: Builtin,
    __args_3: Handle_2<Code>,
) {
    __args.call(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_code_assembler_tester_closure_zone(
    __args: Ptr<CodeAssemblerTesterClosure_3>,
    __args_2: Ptr<Zone>,
) -> Ptr<CallDescriptor> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_wasm_streaming_more_functions_can_be_serialized_callback_closure(
    __args: Ptr<WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure>,
    __args_2: Ptr<CompiledWasmModule>,
) {
    __args.call(Ptr::to(&mut rt::scoped(CompiledWasmModule::new_move(__args_2)).0));
}

#[inline]
pub unsafe fn __invoke_test_body_closure(
    __args: Ptr<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_2(
    __args: Ptr<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_3(
    __args: Ptr<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_4(
    __args: Ptr<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_gc_callback_flags(
    __args: Ptr<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure>,
    __args_2: Ptr<Isolate>,
    __args_3: GCType,
    __args_4: GCCallbackFlags,
) {
    __args.call(__args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_gc_callback_flags_2(
    __args: Ptr<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2>,
    __args_2: Ptr<Isolate>,
    __args_3: GCType,
    __args_4: GCCallbackFlags,
) {
    __args.call(__args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_location_operand(
    __args: impl Fn(pair<LocationOperand, LocationOperand>) -> bool + Copy,
    __args_2: pair<LocationOperand, LocationOperand>,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_machine_representation(
    __args: impl Fn(pair<MachineRepresentation, i32>) -> bool + Copy,
    __args_2: pair<MachineRepresentation, i32>,
) -> bool {
    __args(pair::from_pair_copy_2(__args_2))
}

#[inline]
pub unsafe fn __invoke_speculative_number_equal_closure(
    __args: Ptr<SpeculativeNumberEqualClosure>,
    __args_2: Ptr<Node>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_js_equal_closure(__args: Ptr<JSEqualClosure>, __args_2: Ptr<Node>) { __args.call(__args_2); }

#[inline]
pub unsafe fn __invoke_operator_change_closure_operator_change_closure(
    __args: Ptr<TestSloppyEqualityFactoryOperatorChangeClosure>,
    __args_2: Ptr<Node>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_operator_change_closure_observable_node_state(
    __args: Ptr<TestSloppyEqualityFactoryOperatorChangeClosure_2>,
    __args_2: Ptr<Node>,
    __args_3: Ptr<ObservableNodeState>,
) -> NodeObserverObservation {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref(
    __args: Ptr<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance>,
) -> V<Word32> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_2(
    __args: Ptr<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance>,
) -> V<Word32> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_3(
    __args: Ptr<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance>,
) -> V<Word32> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_4(
    __args: Ptr<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance>,
) -> V<Word32> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_5(__args: Ptr<MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure>) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_6(__args: Ptr<MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure>) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_7(__args: Ptr<MicrotaskQueueTestBufferGrowthTestTestBodyClosure>) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_8(__args: Ptr<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2>) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_9(__args: Ptr<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3>) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_10(__args: Ptr<MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure>) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_5(
    __args: Ptr<ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_6(
    __args: Ptr<ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_11(
    __args: Ptr<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_12(
    __args: Ptr<CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_13(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_14(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_15(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_16(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_17(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_18(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_19(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_20(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_21(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_22(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_23(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure_2>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_24(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_25(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure_2>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_26(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_27(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure_2>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_28(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestTestBodyClosure>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_run_closure(__args: Ptr<PostingThreadRunClosure>) { __args.call(); }

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_29(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_30(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_31(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_32(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_33(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_34(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_35(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_36(
    __args: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_usize(
    __args: Ptr<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure>,
    __args_2: usize,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_usize_2(
    __args: Ptr<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2>,
    __args_2: usize,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_value_serializer_test_with_host_object_closure_value_serializer_test_with_host_object_closure(
    __args: Ptr<ValueSerializerTestWithHostObjectClosure>,
    __args_2: Ptr<Isolate>,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_value_serializer_test_with_host_object_closure_object(
    __args: Ptr<ValueSerializerTestWithHostObjectClosure_2>,
    __args_2: Ptr<Isolate>,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_test_body_closure(
    __args: Ptr<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure>,
    __args_2: Ptr<Isolate>,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_isolate(
    __args: Ptr<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2>,
    __args_2: Ptr<Isolate>,
) -> Local<Object> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_test_body_closure_2(
    __args: Ptr<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure>,
    __args_2: Ptr<Isolate>,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_isolate_2(
    __args: Ptr<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2>,
    __args_2: Ptr<Isolate>,
) -> Local<Object> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_test_body_closure_3(
    __args: Ptr<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure>,
    __args_2: Ptr<Isolate>,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_isolate_3(
    __args: Ptr<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2>,
    __args_2: Ptr<Isolate>,
) -> Local<Object> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_test_body_closure_4(
    __args: Ptr<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure>,
    __args_2: Ptr<Isolate>,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_isolate_4(
    __args: Ptr<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2>,
    __args_2: Ptr<Isolate>,
) -> Local<Object> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_isolate_5(
    __args: Ptr<ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure>,
    __args_2: Ptr<Isolate>,
) -> Local<Object> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_test_body_closure_5(
    __args: Ptr<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4>,
    __args_2: Ptr<Isolate>,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_test_body_closure_6(
    __args: Ptr<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2>,
    __args_2: Ptr<Isolate>,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_test_body_closure_7(
    __args: Ptr<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4>,
    __args_2: Ptr<Isolate>,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_test_body_closure_8(
    __args: Ptr<ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure>,
    __args_2: Ptr<Isolate>,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_arbitrary_flags_closure(
    __args: Ptr<ArbitraryFlagsClosure>,
    __args_2: Flags<i32, i32, i32>,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_json_value(
    __args: Ptr<LanguageServerMessageGotoDefinitionTestTestBodyClosure>,
    __args_2: Ptr<JsonValue>,
) {
    __args.call(Ptr::to(&mut rt::scoped(JsonValue::new_move(__args_2)).0));
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_json_value_2(
    __args: Ptr<LanguageServerMessageGotoDefinitionTestTestBodyClosure_2>,
    __args_2: Ptr<JsonValue>,
) {
    __args.call(Ptr::to(&mut rt::scoped(JsonValue::new_move(__args_2)).0));
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_json_value_3(
    __args: Ptr<LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure>,
    __args_2: Ptr<JsonValue>,
) {
    __args.call(Ptr::to(&mut rt::scoped(JsonValue::new_move(__args_2)).0));
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_json_value_4(
    __args: Ptr<LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure>,
    __args_2: Ptr<JsonValue>,
) {
    __args.call(Ptr::to(&mut rt::scoped(JsonValue::new_move(__args_2)).0));
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_json_value_5(
    __args: Ptr<LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure>,
    __args_2: Ptr<JsonValue>,
) {
    __args.call(Ptr::to(&mut rt::scoped(JsonValue::new_move(__args_2)).0));
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_json_value_6(
    __args: Ptr<LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure>,
    __args_2: Ptr<JsonValue>,
) {
    __args.call(Ptr::to(&mut rt::scoped(JsonValue::new_move(__args_2)).0));
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_json_value_7(
    __args: Ptr<LanguageServerMessageInitializeRequestTestTestBodyClosure>,
    __args_2: Ptr<JsonValue>,
) {
    __args.call(Ptr::to(&mut rt::scoped(JsonValue::new_move(__args_2)).0));
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_json_value_8(
    __args: Ptr<LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure>,
    __args_2: Ptr<JsonValue>,
) {
    __args.call(Ptr::to(&mut rt::scoped(JsonValue::new_move(__args_2)).0));
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_json_value_9(
    __args: Ptr<LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure>,
    __args_2: Ptr<JsonValue>,
) {
    __args.call(Ptr::to(&mut rt::scoped(JsonValue::new_move(__args_2)).0));
}

#[inline]
pub unsafe fn __invoke_test_module_sharing_between_isolates_closure(
    __args: Ptr<TestModuleSharingBetweenIsolatesClosure>,
    __args_2: Ptr<shared_ptr<NativeModule>>,
) {
    __args.call(shared_ptr::new_move(__args_2));
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_graph(
    __args: Ptr<RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure>,
    __args_2: Ptr<Graph>,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_run_wasm_i32_shr_u_on_different_registers_closure(
    __args: Ptr<RunWasmI32ShrUOnDifferentRegistersClosure>,
    __args_2: i32,
    __args_3: i32,
    __args_4: Ptr<bool>,
) -> u32 {
    __args.call(__args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_run_wasm_i32_div_u_on_different_registers_closure(
    __args: Ptr<RunWasmI32DivUOnDifferentRegistersClosure>,
    __args_2: i32,
    __args_3: i32,
    __args_4: Ptr<bool>,
) -> u32 {
    __args.call(__args_2 as u32, __args_3 as u32, __args_4)
}

#[inline]
pub unsafe fn __invoke_run_wasm_i32_rem_u_on_different_registers_closure(
    __args: Ptr<RunWasmI32RemUOnDifferentRegistersClosure>,
    __args_2: i32,
    __args_3: i32,
    __args_4: Ptr<bool>,
) -> u32 {
    __args.call(__args_2 as u32, __args_3 as u32, __args_4)
}

#[inline]
pub unsafe fn __invoke_run_wasm_i64_shr_u_on_different_registers_closure(
    __args: Ptr<RunWasmI64ShrUOnDifferentRegistersClosure>,
    __args_2: isize,
    __args_3: isize,
    __args_4: Ptr<bool>,
) -> usize {
    __args.call(__args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_run_wasm_i64_div_u_on_different_registers_closure(
    __args: Ptr<RunWasmI64DivUOnDifferentRegistersClosure>,
    __args_2: isize,
    __args_3: isize,
    __args_4: Ptr<bool>,
) -> usize {
    __args.call(__args_2 as usize, __args_3 as usize, __args_4)
}

#[inline]
pub unsafe fn __invoke_run_wasm_i64_rem_u_on_different_registers_closure(
    __args: Ptr<RunWasmI64RemUOnDifferentRegistersClosure>,
    __args_2: isize,
    __args_3: isize,
    __args_4: Ptr<bool>,
) -> usize {
    __args.call(__args_2 as usize, __args_3 as usize, __args_4)
}

#[inline]
pub unsafe fn __invoke_run_stream_test_more_functions_can_be_serialized_callback_closure(
    __args: Ptr<RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure>,
    __args_2: shared_ptr<NativeModule>,
) {
    __args.call(shared_ptr::new_copy(__args_2));
}

#[inline]
pub unsafe fn __invoke_run_stream_test_more_functions_can_be_serialized_callback_with_timeout_closure(
    __args: Ptr<RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure>,
    __args_2: shared_ptr<NativeModule>,
) {
    __args.call(shared_ptr::new_copy(__args_2));
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_new_isolate_scope(
    __args: Ptr<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>,
    __args_2: Ptr<NewIsolateScope>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_new_isolate_scope_2(
    __args: Ptr<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>,
    __args_2: Ptr<NewIsolateScope>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_new_isolate_scope_3(
    __args: Ptr<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>,
    __args_2: Ptr<NewIsolateScope>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_new_isolate_scope_4(
    __args: Ptr<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>,
    __args_2: Ptr<NewIsolateScope>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_ts_simd256_verify_scope_closure(__args: Ptr<TSSimd256VerifyScopeClosure>, __args_2: Ptr<Graph>) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_invoke_mock_closure(
    __args: Ptr<InvokeMockClosure>,
    __args_2: FastTypeIdType,
    __args_3: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
) {
    __args.call(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_list_registered_tests_closure(__args: Ptr<ListRegisteredTestsClosure>, __args_2: Ptr<FuzzTest>) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_run_specified_fuzz_test_closure(
    __args: Ptr<RunSpecifiedFuzzTestClosure>,
    __args_2: Ptr<FuzzTest>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_init_closure_then_settle_kind(
    __args: Ptr<AggregateOfImplInitClosureThenSettleKind>,
    __args_2: Ptr<ElementOfImpl<ThenSettleKind>>,
    __args_3: Ptr<ElementOfImpl<OpKind>>,
    __args_4: Ptr<ArbitraryImpl<u8>>,
) -> tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8> {
    __args.call(__args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_init_closure_u8_array(
    ret: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
    __args: Ptr<AggregateOfImplInitClosureSimd128Array>,
    __args_2: Ptr<ElementOfImplWasmOpcode>,
    __args_3: Ptr<ElementOfImplWasmOpcode>,
    __args_4: Ptr<ElementOfImplWasmOpcode>,
    __args_5: Ptr<AggregateOfImplSimd128DomainSimd128Domain>,
    __args_6: Ptr<AggregateOfImplU8InRangeImplU8>,
    __args_7: Ptr<AggregateOfImplU8InRangeImplU8>,
    __args_8: Ptr<AggregateOfImplU8InRangeImplU8>,
    __args_9: Ptr<AggregateOfImplU8InRangeImplU8>,
    __args_10: Ptr<AggregateOfImplU8InRangeImplU8>,
    __args_11: Ptr<AggregateOfImplU8InRangeImplU8>,
    __args_12: Ptr<InRangeImpl<i32>>,
    __args_13: Ptr<ArbitraryImplBool>,
) {
    __args.call(
        ret, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13,
    );
}

#[inline]
pub unsafe fn __invoke_init_closure_simd128(
    ret: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    __args: Ptr<AggregateOfImplInitClosureWasmOpcodeElementOfImpl>,
    __args_2: Ptr<ElementOfImplWasmOpcode>,
    __args_3: Ptr<ElementOfImplWasmOpcode>,
    __args_4: Ptr<ElementOfImplWasmOpcode>,
    __args_5: Ptr<ElementOfImplWasmOpcode>,
    __args_6: Ptr<AggregateOfImplSimd128>,
    __args_7: Ptr<OneOfImplI32>,
    __args_8: Ptr<InRangeImpl<u8>>,
    __args_9: Ptr<InRangeImpl<i32>>,
    __args_10: Ptr<ArbitraryImplBool>,
) {
    __args.call(ret, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10);
}

#[inline]
pub unsafe fn __invoke_init_closure_u8_in_range_impl(
    __args: Ptr<AggregateOfImplInitClosureU8InRangeImpl>,
    __args_2: Ptr<InRangeImpl<u8>>,
    __args_3: Ptr<InRangeImpl<u8>>,
    __args_4: Ptr<InRangeImpl<u8>>,
    __args_5: Ptr<InRangeImpl<u8>>,
    __args_6: Ptr<InRangeImpl<u8>>,
    __args_7: Ptr<InRangeImpl<u8>>,
    __args_8: Ptr<InRangeImpl<u8>>,
    __args_9: Ptr<InRangeImpl<u8>>,
    __args_10: Ptr<InRangeImpl<u8>>,
    __args_11: Ptr<InRangeImpl<u8>>,
    __args_12: Ptr<InRangeImpl<u8>>,
    __args_13: Ptr<InRangeImpl<u8>>,
    __args_14: Ptr<InRangeImpl<u8>>,
    __args_15: Ptr<InRangeImpl<u8>>,
    __args_16: Ptr<InRangeImpl<u8>>,
    __args_17: Ptr<InRangeImpl<u8>>,
) -> array<u8, 16> {
    __args.call(
        __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17,
    )
}

#[inline]
pub unsafe fn __invoke_init_closure_stmt_spec(
    ret: Ptr<TupleU8ListU8>,
    __args: Ptr<AggregateOfImplInitClosureThenExportSpec>,
    __args_2: Ptr<SequenceContainerOfImplEdgeSpec>,
    __args_3: Ptr<ElementOfImpl<DefaultExportKind>>,
    __args_4: Ptr<InRangeImpl<u8>>,
    __args_5: Ptr<AggregateOfImplU8ArbitraryImpl>,
    __args_6: Ptr<SequenceContainerOfImplStmtSpec>,
) {
    __args.call(ret, __args_2, __args_3, __args_4, __args_5, __args_6);
}

#[inline]
pub unsafe fn __invoke_group_element_by_ast_type_closure(
    __args: Ptr<GroupElementByASTTypeClosure>,
    __args_2: Ptr<vector<ASTNode, allocator<ASTNode>>>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_node_count_closure(
    __args: Ptr<NodeCountClosure>,
    __args_2: Ptr<vector<ASTNode, allocator<ASTNode>>>,
) -> usize {
    __args.call_ast_node(__args_2)
}

#[inline]
pub unsafe fn __invoke_init_closure_wasm_opcode(
    __args: Ptr<MapImplInitClosureU8>,
    __args_2: Ptr<ElementOfImplWasmOpcode>,
    __args_3: Ptr<ElementOfImplWasmOpcode>,
    __args_4: Ptr<InRangeImpl<u8>>,
    __args_5: Ptr<InRangeImpl<u8>>,
    __args_6: Ptr<ElementOfImplWasmOpcode>,
    __args_7: Ptr<ElementOfImplWasmOpcode>,
    __args_8: Ptr<InRangeImpl<u8>>,
    __args_9: Ptr<InRangeImpl<u8>>,
    __args_10: Ptr<ElementOfImplWasmOpcode>,
    __args_11: Ptr<InRangeImpl<u8>>,
    __args_12: Ptr<ArbitraryImplBool>,
    __args_13: Ptr<ElementOfImplWasmOpcode>,
    __args_14: Ptr<ArbitraryImplBool>,
) -> tuple_13<ElementOfImplCorpusType, u8, bool> {
    __args.call(
        __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14,
    )
}

#[inline]
pub unsafe fn __invoke_init_closure_function_type(
    ret: Ptr<TupleElementOfImplCorpusTypeVariantList>,
    __args: Ptr<MapImplInitClosureU32>,
    __args_2: Ptr<VariantOfImplFunctionType>,
    __args_3: Ptr<ArbitraryImplBool>,
    __args_4: Ptr<OneOfImplU32>,
) {
    __args.call(ret, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_next_state_closure(
    __args: Ptr<NextStateClosure>,
    __args_2: Ptr<StateTransition>,
    __args_3: Ptr<vector<i16, allocator<i16>>>,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_test_closure_simd128(
    __args: Ptr<FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>>,
    __args_2: Ptr<WasmOpcode>,
    __args_3: Ptr<WasmOpcode>,
    __args_4: Ptr<WasmOpcode>,
    __args_5: Ptr<array<Simd128, 4>>,
    __args_6: Ptr<array<u8, 16>>,
    __args_7: Ptr<array<u8, 16>>,
    __args_8: Ptr<array<u8, 16>>,
    __args_9: Ptr<array<u8, 16>>,
    __args_10: Ptr<array<u8, 16>>,
    __args_11: Ptr<array<u8, 16>>,
    __args_12: Ptr<i32>,
    __args_13: Ptr<bool>,
) {
    __args.call_wasm_opcode_ref(
        __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13,
    );
}

#[inline]
pub unsafe fn __invoke_test_closure_wasm_opcode(
    __args: Ptr<FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>>,
    __args_2: Ptr<WasmOpcode>,
    __args_3: Ptr<WasmOpcode>,
    __args_4: Ptr<WasmOpcode>,
    __args_5: Ptr<WasmOpcode>,
    __args_6: Ptr<array<Simd128, 2>>,
    __args_7: Ptr<i32>,
    __args_8: Ptr<u8>,
    __args_9: Ptr<i32>,
    __args_10: Ptr<bool>,
) {
    __args.call_wasm_opcode_ref(
        __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10,
    );
}

#[inline]
pub unsafe fn __invoke_test_closure(
    __args: Ptr<FixtureDriverTestClosure_2<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>>,
    __args_2: Ptr<string>,
) {
    __args.call_string_tuple(__args_2);
}

#[inline]
pub unsafe fn __invoke_register_fuzz_tests_as_google_tests_closure(
    __args: Ptr<RegisterFuzzTestsAsGoogleTestsClosure>,
    __args_2: Ptr<FuzzTest>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_test_body_closure_ref_37(__args: Ptr<GTestTestAdaptorTestBodyClosure>) { __args.call(); }

#[inline]
pub unsafe fn __invoke_try_read_corpus_from_files_closure(
    __args: Ptr<TryReadCorpusFromFilesClosure>,
    __args_2: string_view,
    __args_3: optional_2<i32>,
    __args_4: Ptr<FuzzTestFuzzerImplInput>,
) {
    __args.call(__args_2, __args_3, Ptr::to(&mut rt::scoped(FuzzTestFuzzerImplInput::new_move(__args_4)).0));
}

#[inline]
pub unsafe fn __invoke_populate_from_seeds_closure(
    __args: Ptr<PopulateFromSeedsClosure>,
    __args_2: string_view,
    __args_3: optional_2<i32>,
    __args_4: Ptr<FuzzTestFuzzerImplInput>,
) {
    __args.call(__args_2, __args_3, Ptr::to(&mut rt::scoped(FuzzTestFuzzerImplInput::new_move(__args_4)).0));
}

#[inline]
pub unsafe fn __invoke_run_in_unit_test_mode_closure(__args: Ptr<RunInUnitTestModeClosure>) { __args.call(); }

#[inline]
pub unsafe fn __invoke_run_one_input_closure(__args: Ptr<RunOneInputClosure>) { __args.call(); }

#[inline]
pub unsafe fn __invoke_run_in_fuzzing_mode_closure(__args: Ptr<RunInFuzzingModeClosure>) { __args.call(); }

#[inline]
pub unsafe fn __invoke_handle_crash_closure(__args: Ptr<HandleCrashClosure>, __args_2: Ptr<OldSignalHandler>) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_read_reproducer_to_minimize_closure(
    __args: Ptr<ReadReproducerToMinimizeClosure>,
    __args_2: string_view,
    __args_3: optional_2<i32>,
    __args_4: Ptr<FuzzTestFuzzerImplInput>,
) {
    __args.call(__args_2, __args_3, Ptr::to(&mut rt::scoped(FuzzTestFuzzerImplInput::new_move(__args_4)).0));
}

#[inline]
pub unsafe fn __invoke_for_each_input_closure(
    ret: Ptr<Status>,
    __args: Ptr<ForEachInputClosure>,
    __args_2: string_view,
    __args_3: optional_2<i32>,
    __args_4: Ptr<string>,
) {
    __args.call(ret, __args_2, __args_3, Ptr::to(&mut rt::scoped(string::new_move(__args_4)).0));
}

#[inline]
pub unsafe fn __invoke_minimize_corpus_if_in_minimization_mode_closure(
    __args: Ptr<MinimizeCorpusIfInMinimizationModeClosure>,
    __args_2: string_view,
    __args_3: optional_2<i32>,
    __args_4: Ptr<FuzzTestFuzzerImplInput>,
) {
    __args.call(__args_2, __args_3, Ptr::to(&mut rt::scoped(FuzzTestFuzzerImplInput::new_move(__args_4)).0));
}

#[inline]
pub unsafe fn __invoke_from_corpus_closure_i32(
    ret: Ptr<IRObject>,
    __args: Ptr<FromCorpusClosure<TupleI32I32U8>>,
    __args_2: Ptr<i32>,
    __args_3: Ptr<i32>,
    __args_4: Ptr<vector<u8, allocator<u8>>>,
) {
    __args.call(ret, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_from_corpus_closure_u8(
    ret: Ptr<IRObject>,
    __args: Ptr<FromCorpusClosure<array<u8, 16>>>,
    __args_2: Ptr<u8>,
    __args_3: Ptr<u8>,
    __args_4: Ptr<u8>,
    __args_5: Ptr<u8>,
    __args_6: Ptr<u8>,
    __args_7: Ptr<u8>,
    __args_8: Ptr<u8>,
    __args_9: Ptr<u8>,
    __args_10: Ptr<u8>,
    __args_11: Ptr<u8>,
    __args_12: Ptr<u8>,
    __args_13: Ptr<u8>,
    __args_14: Ptr<u8>,
    __args_15: Ptr<u8>,
    __args_16: Ptr<u8>,
    __args_17: Ptr<u8>,
) {
    __args.call(
        ret, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17,
    );
}

#[inline]
pub unsafe fn __invoke_to_corpus_closure_i32_2(
    __args: Ptr<IRObjectToCorpusClosure<array<i32, 4>>>,
    __args_2: Ptr<optional_2<i32>>,
    __args_3: Ptr<optional_2<i32>>,
    __args_4: Ptr<optional_2<i32>>,
    __args_5: Ptr<optional_2<i32>>,
) -> optional_3<array<i32, 4>> {
    __args.call(__args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __invoke_to_corpus_closure_bool(
    ret: Ptr<OptionalI32TupleBool>,
    __args: Ptr<IRObjectToCorpusClosure<TupleI32I32U8Allocator>>,
    __args_2: Ptr<optional_2<i32>>,
    __args_3: Ptr<optional_2<i32>>,
    __args_4: Ptr<OptionalU8Vector>,
    __args_5: Ptr<optional_2<bool>>,
) {
    __args.call(ret, __args_2, __args_3, __args_4, __args_5);
}

#[inline]
pub unsafe fn __invoke_to_corpus_closure_to_corpus_closure(
    ret: Ptr<OptionalI32TupleU8>,
    __args: Ptr<IRObjectToCorpusClosure<TupleI32I32U8>>,
    __args_2: Ptr<optional_2<i32>>,
    __args_3: Ptr<optional_2<i32>>,
    __args_4: Ptr<OptionalU8Vector>,
) {
    __args.call(ret, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_to_corpus_closure_i32(
    __args: Ptr<IRObjectToCorpusClosure<tuple_1_2>>,
    __args_2: Ptr<optional_2<i32>>,
) -> OptionalI32Tuple {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_to_corpus_closure_string(
    ret: Ptr<OptionalStringTupleI8>,
    __args: Ptr<IRObjectToCorpusClosure<TupleStringBasicStringI8>>,
    __args_2: Ptr<OptionalStringBasicString>,
) {
    __args.call(ret, __args_2);
}

#[inline]
pub unsafe fn __invoke_to_corpus_closure_u8(
    __args: Ptr<IRObjectToCorpusClosure<array<u8, 16>>>,
    __args_2: Ptr<optional_2<u8>>,
    __args_3: Ptr<optional_2<u8>>,
    __args_4: Ptr<optional_2<u8>>,
    __args_5: Ptr<optional_2<u8>>,
    __args_6: Ptr<optional_2<u8>>,
    __args_7: Ptr<optional_2<u8>>,
    __args_8: Ptr<optional_2<u8>>,
    __args_9: Ptr<optional_2<u8>>,
    __args_10: Ptr<optional_2<u8>>,
    __args_11: Ptr<optional_2<u8>>,
    __args_12: Ptr<optional_2<u8>>,
    __args_13: Ptr<optional_2<u8>>,
    __args_14: Ptr<optional_2<u8>>,
    __args_15: Ptr<optional_2<u8>>,
    __args_16: Ptr<optional_2<u8>>,
    __args_17: Ptr<optional_2<u8>>,
) -> optional_3<array<u8, 16>> {
    __args.call(
        __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17,
    )
}

#[inline]
pub unsafe fn __invoke_print_corpus_value_closure_2(
    __args: Ptr<AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode>,
    __args_2: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __args.call(__args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_print_corpus_value_closure_3(
    __args: Ptr<AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl>,
    __args_2: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __args.call(__args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_print_corpus_value_closure(
    __args: Ptr<AggregatePrinterPrintCorpusValueClosureU8>,
    __args_2: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __args.call(__args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_generate_closure(__args: Ptr<GenerateClosure>, __args_2: Ptr<u32>) { __args.call(__args_2); }

#[inline]
pub unsafe fn __invoke_generic_construct_closure(
    __args: Ptr<GenericConstructClosureCopyableAnyList>,
    __args_2: Ptr<__alt<0, CopyableAny>>,
) {
    __args.call_copyable_any_copy_constructor(__args_2);
}

#[inline]
pub unsafe fn __invoke_generic_construct_closure_move(
    __args: Ptr<GenericConstructClosureCopyableAnyTuple>,
    __args_2: Ptr<__alt<0, CopyableAny>>,
) {
    __args.call_copyable_any_move_constructor(__args_2);
}

#[inline]
pub unsafe fn __invoke_i32(__args: impl Fn(pair<i32, i32>) -> bool + Copy, __args_2: pair<i32, i32>) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_fn_ref(__args: Option<unsafe fn(*mut Regexp) -> bool>, __args_2: Ptr<Regexp>) -> bool {
    rt::known(__args)(__args_2.raw())
}

#[inline]
pub unsafe fn __invoke_arbitrary_float32_closure(
    __args: Ptr<ArbitraryFloat32Closure_2>,
    __args_2: Float32,
) -> OptionalU32Tuple {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_arbitrary_simd_closure(
    __args: Ptr<ArbitrarySimdClosure_2>,
    __args_2: Simd128,
) -> OptionalI32Array {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_runtime_closure(__args: Ptr<RuntimeClosure>, __args_2: string_view, __args_3: Span<string>) {
    __args.call(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_fn_any_invocable(__args: Ptr<AnyInvocable_2>, __args_2: string_view, __args_3: Span<string>) {
    Impl_2::<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span<string>)>::call_string_view(
        &*__args, __args_2, __args_3,
    );
}

#[inline]
pub unsafe fn __invoke_impl_bernoulli(__args: Ptr<ImplBernoulli>, __args_2: f64) -> bool { __args.call(__args_2) }

#[inline]
pub unsafe fn __invoke_member_bind_front_t_ref(
    __args: Ptr<__bind_front_t<Ptr<FuzzTestFuzzerImpl>>>,
    __args_2: string_view,
    __args_3: optional_2<i32>,
    __args_4: Ptr<FuzzTestFuzzerImplInput>,
) {
    __args.call_with_2_args(__args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_member_bind_front_t(__args: Ptr<__bind_front_t<Ptr<RuntimeWatchdog>>>) { __args.call(); }

#[inline]
pub unsafe fn __invoke_usize_once_impl(__args: StdFunctionAdaptor<OnceImpl<i32, usize>>) -> usize { __args.call() }

#[inline]
pub unsafe fn __invoke_test_body_closure_std_function_adaptor(
    __args: StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>,
) {
    __args.call();
}

#[inline]
pub unsafe fn __invoke_usize_impl(__args: ReturnActionImpl<i32, usize>) -> usize { __args.call() }

#[inline]
pub unsafe fn __invoke_action_adaptor(__args: ActionAdaptor<function_3<usize>>) -> usize { __args.call() }

#[inline]
pub unsafe fn __invoke_action_adaptor_2(__args: ActionAdaptor<function_6>) { __args.call(); }

#[inline]
pub unsafe fn __invoke_closure(
    __args: Ptr<Closure>,
    __args_2: Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_member_ref(
    __args: Ptr<rt::MemberFn>,
    __args_2: Ptr<FuzzTestFuzzerImpl>,
    __args_3: string_view,
    __args_4: optional_2<i32>,
    __args_5: Ptr<FuzzTestFuzzerImplInput>,
) {
    (*__args)
        .get::<unsafe fn(*mut FuzzTestFuzzerImpl, string_view, usize, *const FuzzTestFuzzerImplInput), _>(__args_2)(
        (*__args).adjust(__args_2).raw(),
        __args_3,
        rt::same_bytes(__args_4),
        __args_5.raw(),
    );
}

impl __invoke_void_return_wrapper<Ptr<rt::c_void>> {
    #[inline]
    pub unsafe fn __call(
        __args: Ptr<TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure>,
        __args_2: usize,
    ) -> Ptr<rt::c_void> {
        Ptr::null()
    }
}

#[inline]
pub unsafe fn __invoke_r(
    __args: Ptr<TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure>,
    __args_2: usize,
) -> Ptr<rt::c_void> {
    __invoke_void_return_wrapper::<Ptr<rt::c_void>>::__call(__args, __args_2)
}

pub const IS_SAME_V: bool = false;

pub static IS_SAME_V_C0_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub const IS_SAME_V_OP_MASK_T: bool = true;

pub static IS_SAME_V_A11F8_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V_OP_MASK_T);

pub static IS_SAME_V_B11F8_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0100_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0100_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A0_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C0_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A11F8_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B11F8_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V_OP_MASK_T);

pub static IS_SAME_V_B0_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0100_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0100_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A0_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C0_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A11F8_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B11F8_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V_OP_MASK_T);

pub static IS_SAME_V_B0100_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0100_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A0_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C0_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A11F8_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B11F8_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0100_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V_OP_MASK_T);

pub static IS_SAME_V_D0100_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A0_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C0_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A11F8_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B11F8_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0100_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0100_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V_OP_MASK_T);

pub static IS_SAME_V_A0_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C0_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A11F8_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B11F8_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0100_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0100_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A0_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V_OP_MASK_T);

pub static IS_SAME_V_C0_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A11_F8_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B11_F8_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0100_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0100_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A0_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);
