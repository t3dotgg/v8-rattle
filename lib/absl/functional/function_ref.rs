// Copyright 2019 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: function_ref.h
// -----------------------------------------------------------------------------
//
// This header file defines the `absl::FunctionRef` type for holding a
// non-owning reference to an object of any invocable type. This function
// reference is typically most useful as a type-erased argument type for
// accepting function types that neither take ownership nor copy the type; using
// the reference type in this case avoids a copy and an allocation. Best
// practices of other non-owning reference-like objects (such as
// `absl::string_view`) apply here.
//
//  An `absl::FunctionRef` is similar in usage to a `std::function` but has the
//  following differences:
//
//  * It doesn't own the underlying object.
//  * It doesn't have a null or empty state.
//  * It never performs deep copies or allocations.
//  * It's much faster and cheaper to construct.
//  * It's trivially copyable and destructable.
//
// Generally, `absl::FunctionRef` should not be used as a return value, data
// member, or to initialize a `std::function`. Such usages will often lead to
// problematic lifetime issues. Once you convert something to an
// `absl::FunctionRef` you cannot make a deep copy later.
//
// This class is suitable for use wherever a "const std::function<>&"
// would be used without making a copy. ForEach functions and other versions of
// the visitor pattern are a good example of when this class should be used.
//
// This class is trivial to copy and should be passed by value.
//
// From third_party/abseil-cpp/absl/functional/function_ref.h

use crate::lib::absl::functional::internal::function_ref::{
    VoidPtr, invoke_object_plain_assert_hash_eq_consistent_impl_closure, invoke_object_plain_set_code_closure,
    invoke_object_plain_to_string_closure,
};
use crate::lib::absl::strings::cord::Cord;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::src::common::globals::CreateArgumentsType;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey, HashKeyI32I32, HashKeyU32, HashKeyUsize, HashKeyWasmCodePointer,
};
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::AssertHashEqConsistentImplClosure;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::StatusRepToStringClosure;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::status_builder::SetCodeClosure;
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::StartThreadForTaskAndJoinClosure;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api::ContextSwitchClosure;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKeyBinding, HashKeyBinding_2, HashKeyNode, HashKeyScope,
};
#[cfg(feature = "shell")]
use crate::src::d8::d8::{
    JoinAllWorkerAndIsolateThreadsClosure, MainClosure, QuitOnceClosure, WaitForAllWorkerAndIsolateThreadsClosure,
    WorkerTerminateAndWaitClosure,
};
#[cfg(feature = "testing")]
use crate::test_::inspector::task_runner::GetNextClosure;
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{HashKeyItem, HashKeyUsizePair};
#[cfg(feature = "unittests")]
use crate::lib::json::value::Value;
#[cfg(feature = "unittests")]
use crate::lib::vector::{
    VectorIdentityMapOnClientThread, VectorInfiniteLooperThread, VectorTrustedToSharedTrustedPointerOnClient,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::api::isolate_unittest::IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::OneOfImplConstructorOfClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode, AggregatePrinterPrintCorpusValueClosureU8,
    AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::concurrent_allocation_unittest::{
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure,
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure,
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2,
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure,
    ConcurrentBlackAllocationThreadRunClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::VerifyMarkingClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_allocator_unittest::HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_unittest::TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::local_handles_unittest::LocalHandlesThreadRunClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::persistent_handles_unittest::PersistentHandlesThreadRunClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::shared_heap_unittest::{
    ConcurrentThreadRunClosure, SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure,
    SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure,
    SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure, StateWithHandle, StateWithRawPointer,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::strings::shared_strings_unittest::{
    IsolateParkOnDisposeWrapperClosure, SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure,
};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKeyDFAState, HashKeyFastTypeIdType, HashKeyI32Vector, HashKeyRegexp, HashKeySnapshotScopeId,
    HashKeyStringDictionaryEntry, HashKeyU16Vector, HashKeyU8Vector,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::fuzzing_bit_gen::{
    FuzzingBitGenInvokeMockClosure, FuzzingBitGenInvokeMockClosure_2,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::init_fuzztest::{ListRegisteredTestsClosure, RunSpecifiedFuzzTestClosure};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplDriverActionSpec, AggregateOfImplFieldType, AggregateOfImplFn,
    AggregateOfImplI32, AggregateOfImplI32Vector, AggregateOfImplModule, AggregateOfImplModuleGraphSpec,
    AggregateOfImplRecursionGroup, AggregateOfImplStringStringBasicString,
    AggregateOfImplStringStringSequenceContainerOfImpl, AggregateOfImplStringValue, AggregateOfImplValType,
    AggregateOfImplWasmOpcode, AggregateOfImplYes, AggregateOfImpl_2,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImplBool, ArbitraryImplString,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplFieldType, SequenceContainerOfImplI32,
    SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::MapImplValue;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::googletest_adaptor::RegisterFuzzTestsAsGoogleTestsClosure;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    ForEachInputClosure, FuzzTest, FuzzTestFuzzerImpl, FuzzTestFuzzerImplInput,
    MinimizeCorpusIfInMinimizationModeClosure, PopulateFromSeedsClosure, ReadReproducerToMinimizeClosure,
    RuntimePrintReportClosure, RuntimePrintReportClosure_2, TryReadCorpusFromFilesClosure,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::status::SetMessageClosure;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::subprocess::{
    RunCommandClosure, RunCommandClosure_2, RunCommandClosure_3,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinterPrintCorpusValueClosureConstructorOfClosure, AggregatePrinterPrintCorpusValueClosureFloat32,
    AggregatePrinterPrintCorpusValueClosureFuzzExtMulPairwiseTree,
    AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplArray,
    AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplTuple,
    AggregatePrinterPrintCorpusValueClosureI32InRangeImplI32, AggregatePrinterPrintCorpusValueClosureSimd128,
    AggregatePrinterPrintCorpusValueClosureSimd128Array, AggregatePrinterPrintCorpusValueClosureSimd128DomainArray,
    AggregatePrinterPrintCorpusValueClosureSimd128DomainDomain, AggregatePrinterPrintCorpusValueClosureU16,
    AggregatePrinterPrintCorpusValueClosureU8Domain, AggregatePrinterPrintCorpusValueClosureU8SequenceContainerOfImpl,
    AggregatePrinterPrintCorpusValueClosureWasmOpcode,
};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::{DFAState, StateHash};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::Prefilter;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterHash;
#[cfg(feature = "v8")]
use crate::src::api::api::RetryCustomAllocateClosure;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::JSFunctionRef;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_wrappers::{
    WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure,
    WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2,
};
#[cfg(feature = "v8")]
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::WaitUntilCompilationJobsDoneClosure;
#[cfg(feature = "v8")]
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::HashtableFreeFunctionsAccessEraseIfClosure;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::DeinitClosure;
#[cfg(feature = "v8")]
use crate::src::heap::base::stack::IteratePointersForTestingClosure;
#[cfg(feature = "v8")]
use crate::src::heap::collection_barrier::AwaitCollectionBackgroundClosure;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap::FinalizeGarbageCollectionClosure;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::marker::VisitLocalRootsClosure;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::object_allocator::{
    ObjectAllocatorOutOfLineAllocateImplClosure, ObjectAllocatorOutOfLineAllocateImplClosure_2,
};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_heap::CollectGarbageForTestingClosure;
#[cfg(feature = "v8")]
use crate::src::heap::factory::Factory;
#[cfg(feature = "v8")]
use crate::src::heap::factory_base::NewJSDispatchHandleClosure;
#[cfg(feature = "v8")]
use crate::src::heap::heap::{
    AllocateExternalBackingStoreClosure, CollectGarbageWithRetryClosure, HeapCollectGarbageClosure,
    MarkReachableObjectsClosure,
};
#[cfg(feature = "v8")]
use crate::src::heap::heap_allocator::AllocateRawSlowPathClosure;
#[cfg(feature = "v8")]
use crate::src::heap::local_factory::LocalFactory;
#[cfg(feature = "v8")]
use crate::src::heap::local_heap::{
    ExecuteBackgroundThreadWhileParkedClosure, ExecuteMainThreadWhileParkedClosure, ExecuteWhileParkedClosure,
    SleepInSafepointClosure,
};
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::{HashMutablePage, MutablePage};
#[cfg(feature = "v8")]
use crate::src::heap::parked_scope::{
    ParkedJoinClosure, ParkedMutexGuardClosure, ParkedMutexGuardIfClosure, ParkedWaitClosure,
};
#[cfg(feature = "v8")]
use crate::src::heap::safepoint::{EnterGlobalSafepointScopeClosure, LockMutexClosure};
#[cfg(feature = "v8")]
use crate::src::interpreter::interpreter::ExecuteJobImplClosure;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_concurrent_dispatcher::AwaitCompileJobsClosure;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{
    BuildForOfNextFallbackClosure, BuildForOfNextFallbackClosure_2, BuildForOfNextFallbackClosure_3,
    MaglevGraphBuilder, MaglevGraphBuilderBuildCallKnownJSFunctionClosure,
    MaglevGraphBuilderBuildCallKnownJSFunctionClosure_2,
    MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure,
    MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_2,
    MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_3,
    MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure,
    MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_2,
    MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_3,
    MaglevGraphBuilderBuildVirtualArgumentsObjectClosure, MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2,
    MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3, MaglevGraphBuilderClosure, MaglevGraphBuilderClosure_2,
    MaglevGraphBuilderTryBuildElementAccessOnStringClosure, MaglevGraphBuilderTryBuildElementAccessOnStringClosure_2,
    MaglevGraphBuilderTryBuildElementAccessOnStringClosure_3,
    MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure,
    MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_2,
    MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_3, MaglevGraphBuilderTryBuildNewConsStringClosure,
    MaglevGraphBuilderTryBuildNewConsStringClosure_2, MaglevGraphBuilderTryBuildNewConsStringClosure_3,
    MaglevGraphBuilderTryBuildNewConsStringClosure_4, MaglevGraphBuilderTryBuildNewConsStringClosure_5,
    MaglevGraphBuilderTryBuildNewConsStringClosure_6, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure,
    MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3,
    MaglevGraphBuilderTryReduceArrayForEachClosure, MaglevGraphBuilderTryReduceArrayForEachClosure_2,
    MaglevGraphBuilderTryReduceArrayMapClosure, MaglevGraphBuilderTryReduceArrayMapClosure_2,
    MaglevGraphBuilderTryReduceArrayMapClosure_3, MaglevGraphBuilderTryReduceArrayMapClosure_4,
    MaglevGraphBuilderTryReduceConstructArrayConstructorClosure,
    MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_2,
    MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_3,
    MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure,
    MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_2,
    MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_3,
    MaglevGraphBuilderTryReduceGetIteratorClosure, MaglevGraphBuilderTryReduceGetIteratorClosure_2,
    MaglevGraphBuilderTryReduceGetIteratorClosure_3, MaglevGraphBuilderTryReduceGetIteratorClosure_4,
    MaglevGraphBuilderTryReduceGetIteratorClosure_5, MaglevGraphBuilderTryReduceGetIteratorClosure_6,
    MaglevGraphBuilderTryReduceReflectGetClosure, MaglevGraphBuilderTryReduceReflectGetClosure_2,
    MaglevGraphBuilderTryReduceReflectGetClosure_3, MaglevGraphBuilderTryReduceReflectHasClosure,
    MaglevGraphBuilderTryReduceReflectHasClosure_2, MaglevGraphBuilderTryReduceReflectHasClosure_3,
    MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure,
    MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2,
    MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3, TryBuildNamedAccessClosure,
    TryReduceArrayIteratorForOfNextClosure, TryReduceArrayIteratorForOfNextClosure_2,
    TryReduceArrayIteratorForOfNextClosure_3, TryReduceCollectionIteratorPrototypeNextClosure,
    VisitDefineKeyedOwnPropertyClosure, VisitSetKeyedPropertyClosure, VisitSetPrivateFieldClosure,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_optimizer::{MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer, VisitCallClosure};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_loop_peeler::RemovePeeledBodyValuesFromBackedgeKNAsClosure;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::{
    BranchBuilder, MaglevReducerBuildFloat64SignClosure, MaglevReducerBuildFloat64SignClosure_2,
    MaglevReducerBuildFloat64SignClosure_3, MaglevReducerBuildFloat64SignClosure_4, MaglevReducerBuildInt32MaxClosure,
    MaglevReducerBuildInt32MaxClosure_2, MaglevReducerBuildInt32MinClosure, MaglevReducerBuildInt32MinClosure_2,
    MaglevReducerBuildInt32SignClosure, MaglevReducerBuildInt32SignClosure_2, MaglevReducerBuildInt32SignClosure_3,
    MaglevReducerBuildInt32SignClosure_4, MaglevReducerEagerDeoptFrameScope, MaglevReducerLazyDeoptFrameScope,
    MaglevReducerTryReduceArrayPrototypeAtClosure, MaglevReducerTryReduceArrayPrototypeAtClosure_2,
    MaglevReducerTryReduceArrayPrototypeAtClosure_3, MaglevReducerTryReduceArrayPrototypeAtClosure_4,
    MaglevReducerTryReduceArrayPrototypeAtClosure_5, MaglevReducerTryReduceArrayPrototypeAtClosure_6,
    MaglevReducerTryReduceStringPrototypeCharAtClosure, MaglevReducerTryReduceStringPrototypeCharAtClosure_2,
    MaglevReducerTryReduceStringPrototypeCharCodeAtClosure, MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2,
    MaglevReducerTryReduceStringPrototypeCodePointAtClosure, MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2,
    MaglevReducerTryReduceStringPrototypeSliceClosure, MaglevReducerTryReduceStringPrototypeSliceClosure_2,
    ReduceResult, TryWithArrayIterationArgsClosure, TryWithArrayIterationArgsClosure_2,
};
#[cfg(feature = "v8")]
use crate::src::objects::backing_store::{
    BackingStoreTryAllocateAndPartiallyCommitMemoryClosure, BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2,
};
#[cfg(feature = "v8")]
use crate::src::objects::objects::ObjectHasher;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::TaggedHeapObject;
#[cfg(feature = "v8")]
use crate::src::parsing::parser::ParseOnBackgroundClosure;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_profiler::{QueryObjectsClosure, TakeSnapshotClosure, WriteSnapshotToDiskAfterGCClosure};
#[cfg(feature = "v8")]
use crate::src::regexp::x64::regexp_macro_assembler_x64::{SkipUntilBitInTableClosure, SkipUntilOneOfMasked3Closure};
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_test::RuntimeWaitUntilBlockedImplClosure;
#[cfg(feature = "v8")]
use crate::src::snapshot::snapshot::SerializeDeserializeAndVerifyForTestingClosure;
#[cfg(feature = "v8")]
use crate::src::wasm::stacks::{GetBufferSizeAndAlignmentForClosure, IterateWasmFXRootsClosure};
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface::{
    ContBindClosure, ResumeClosure, ResumeHandlerClosure, TurboshaftGraphBuildingInterfaceSuspendClosure,
    TurboshaftGraphBuildingInterfaceSuspendClosure_2, TurboshaftGraphBuildingInterfaceSwitchClosure,
    UnpackResumeReturnsClosure,
};
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalValueType, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NewNativeModuleClosure;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKeyAbort, HashKeyAllocateElementsArray, HashKeyAllocateOp, HashKeyAllocationBlock, HashKeyArgumentsElements,
    HashKeyArgumentsLength, HashKeyAssertInt32, HashKeyAssertPeeled, HashKeyAssertRangeFloat64,
    HashKeyAssertRangeInt32, HashKeyAssumeMap, HashKeyAssumeType, HashKeyAstRawString, HashKeyBasePage,
    HashKeyBasicBlock, HashKeyBasicBlock_2, HashKeyBigIntBinaryOperation, HashKeyBigIntCompare, HashKeyBigIntNegate,
    HashKeyBlock, HashKeyBlockIndex, HashKeyBranchIfFloat64Compare, HashKeyBranchIfFloat64IsHole,
    HashKeyBranchIfFloat64IsUndefinedOrHole, HashKeyBranchIfFloat64ToBooleanTrue,
    HashKeyBranchIfHoleyFloat64ToBooleanTrue, HashKeyBranchIfInt32BitwiseAndNonZero, HashKeyBranchIfInt32Compare,
    HashKeyBranchIfInt32ToBooleanTrue, HashKeyBranchIfIntPtrToBooleanTrue, HashKeyBranchIfJSReceiver,
    HashKeyBranchIfReferenceEqual, HashKeyBranchIfRootConstant, HashKeyBranchIfSmi, HashKeyBranchIfToBooleanTrue,
    HashKeyBranchIfTypedArrayBounds, HashKeyBranchIfUint32Compare, HashKeyBranchIfUndefinedOrNull,
    HashKeyBranchIfUndetectable, HashKeyBuiltinStringFromCharCode, HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt,
    HashKeyCall, HashKeyCallBuiltin, HashKeyCallForwardVarargs, HashKeyCallKnownApiFunction, HashKeyCallKnownBuiltin,
    HashKeyCallKnownJSFunction, HashKeyCallRuntime, HashKeyCallSelf, HashKeyCallWithArrayLike, HashKeyCallWithSpread,
    HashKeyChangeFloat64ToHoleyFloat64, HashKeyChangeInt32ToFloat64, HashKeyChangeInt32ToHoleyFloat64,
    HashKeyChangeIntPtrToFloat64, HashKeyChangeUint32ToFloat64, HashKeyChangeUint32ToHoleyFloat64,
    HashKeyCheckCacheIndicesNotCleared, HashKeyCheckConstructResult, HashKeyCheckDerivedConstructResult,
    HashKeyCheckDetectableCallable, HashKeyCheckDynamicValue, HashKeyCheckFloat64IsSmi, HashKeyCheckFloat64SameValue,
    HashKeyCheckHeapObject, HashKeyCheckHoleyFloat64IsSmi, HashKeyCheckHoleyFloat64NotHoleOrUndefined,
    HashKeyCheckHomomorphicMap, HashKeyCheckInstanceType, HashKeyCheckInt32Condition, HashKeyCheckInt32IsSmi,
    HashKeyCheckIntPtrIsSmi, HashKeyCheckJSDataViewBounds, HashKeyCheckJSReceiverOrNullOrUndefined,
    HashKeyCheckMaglevType, HashKeyCheckMaps, HashKeyCheckMapsWithAlreadyLoadedMap, HashKeyCheckMapsWithMigration,
    HashKeyCheckMapsWithMigrationAndDeopt, HashKeyCheckNotHole, HashKeyCheckNotUndefined, HashKeyCheckNumber,
    HashKeyCheckSmi, HashKeyCheckString, HashKeyCheckStringOrOddball, HashKeyCheckStringOrStringWrapper,
    HashKeyCheckSymbol, HashKeyCheckTypedArrayBounds, HashKeyCheckTypedArrayValid, HashKeyCheckUint32IsSmi,
    HashKeyCheckValue, HashKeyCheckValueEqualsInt32, HashKeyCheckValueEqualsString, HashKeyCheckedFloat64ToInt32,
    HashKeyCheckedFloat64ToSmiSizedInt32, HashKeyCheckedFloat64ToUint32, HashKeyCheckedHoleyFloat64ToFloat64,
    HashKeyCheckedHoleyFloat64ToInt32, HashKeyCheckedHoleyFloat64ToSmiSizedInt32, HashKeyCheckedHoleyFloat64ToUint32,
    HashKeyCheckedInt32ToUint32, HashKeyCheckedIntPtrToInt32, HashKeyCheckedIntPtrToUint32,
    HashKeyCheckedInternalizedString, HashKeyCheckedNumberOrOddballToFloat64,
    HashKeyCheckedNumberOrOddballToHoleyFloat64, HashKeyCheckedNumberOrOddballToUint8Clamped,
    HashKeyCheckedNumberToFloat64, HashKeyCheckedNumberToInt32, HashKeyCheckedObjectToIndex,
    HashKeyCheckedSmiDecrement, HashKeyCheckedSmiIncrement, HashKeyCheckedSmiSizedInt32, HashKeyCheckedSmiTagFloat64,
    HashKeyCheckedSmiTagHoleyFloat64, HashKeyCheckedSmiTagInt32, HashKeyCheckedSmiTagIntPtr,
    HashKeyCheckedSmiTagUint32, HashKeyCheckedSmiUntag, HashKeyCheckedUint32ToInt32, HashKeyCheckpointedJump,
    HashKeyConsStringMap, HashKeyConstantGapMove, HashKeyConstruct, HashKeyConstructForwardVarargs,
    HashKeyConstructWithSpread, HashKeyConvertHoleToUndefined, HashKeyConvertReceiver, HashKeyCppGCManagedBase,
    HashKeyCppHeapExternalObject, HashKeyCreateArrayLiteral, HashKeyCreateClosure, HashKeyCreateFastArrayElements,
    HashKeyCreateFunctionContext, HashKeyCreateObjectLiteral, HashKeyCreateRegExpLiteral,
    HashKeyCreateShallowArrayLiteral, HashKeyCreateShallowObjectLiteral, HashKeyDead, HashKeyDeadValue,
    HashKeyDebugBreak, HashKeyDefineKeyedOwnGeneric, HashKeyDefineNamedOwnGeneric, HashKeyDeleteProperty, HashKeyDeopt,
    HashKeyDeoptFrame, HashKeyEnsureWritableFastElements, HashKeyExtendPropertiesBackingStore, HashKeyExternalString,
    HashKeyFastCreateClosure, HashKeyFloat64Abs, HashKeyFloat64Add, HashKeyFloat64Compare, HashKeyFloat64Constant,
    HashKeyFloat64CountLeadingZeros, HashKeyFloat64Divide, HashKeyFloat64Exponentiate, HashKeyFloat64Ieee754Binary,
    HashKeyFloat64Ieee754Unary, HashKeyFloat64Max, HashKeyFloat64Min, HashKeyFloat64Modulus, HashKeyFloat64Multiply,
    HashKeyFloat64Negate, HashKeyFloat64Round, HashKeyFloat64RoundToFloat32, HashKeyFloat64SameValue,
    HashKeyFloat64SpeculateSafeAdd, HashKeyFloat64Sqrt, HashKeyFloat64Subtract, HashKeyFloat64ToBoolean,
    HashKeyFloat64ToSilencedFloat64, HashKeyFloat64ToString, HashKeyFloat64ToTagged, HashKeyFloat64ToUint8Clamped,
    HashKeyForInNext, HashKeyForInPrepare, HashKeyFulfillPromise, HashKeyFunctionEntryStackCheck, HashKeyGapMove,
    HashKeyGeneratorRestoreRegister, HashKeyGeneratorStore, HashKeyGenericAdd, HashKeyGenericBitwiseAnd,
    HashKeyGenericBitwiseNot, HashKeyGenericBitwiseOr, HashKeyGenericBitwiseXor, HashKeyGenericDecrement,
    HashKeyGenericDivide, HashKeyGenericEqual, HashKeyGenericExponentiate, HashKeyGenericGreaterThan,
    HashKeyGenericGreaterThanOrEqual, HashKeyGenericIncrement, HashKeyGenericLessThan, HashKeyGenericLessThanOrEqual,
    HashKeyGenericModulus, HashKeyGenericMultiply, HashKeyGenericNegate, HashKeyGenericShiftLeft,
    HashKeyGenericShiftRight, HashKeyGenericShiftRightLogical, HashKeyGenericStrictEqual, HashKeyGenericSubtract,
    HashKeyGetContinuationPreservedEmbedderData, HashKeyGetIterator, HashKeyGetKeyedGeneric,
    HashKeyGetSecondReturnedValue, HashKeyGetTemplateObject, HashKeyHandleNoHeapWritesInterrupt,
    HashKeyHasInPrototypeChain, HashKeyHeapConstant, HashKeyHeapObjectHeader, HashKeyHeapObjectHeader_2,
    HashKeyHeapObjectHeader_3, HashKeyHoleyFloat64Constant, HashKeyHoleyFloat64IsUndefinedOrHole,
    HashKeyHoleyFloat64ToTagged, HashKeyIdentity, HashKeyInitialValue, HashKeyInlinedAllocation, HashKeyInstruction,
    HashKeyInt32AbsWithOverflow, HashKeyInt32Add, HashKeyInt32AddWithOverflow, HashKeyInt32BitwiseAnd,
    HashKeyInt32BitwiseNot, HashKeyInt32BitwiseOr, HashKeyInt32BitwiseXor, HashKeyInt32Compare, HashKeyInt32Constant,
    HashKeyInt32CountLeadingZeros, HashKeyInt32Decrement, HashKeyInt32DecrementWithOverflow, HashKeyInt32Divide,
    HashKeyInt32DivideWithOverflow, HashKeyInt32Increment, HashKeyInt32IncrementWithOverflow,
    HashKeyInt32ModulusWithOverflow, HashKeyInt32Multiply, HashKeyInt32MultiplyOverflownBits,
    HashKeyInt32MultiplyWithOverflow, HashKeyInt32NegateWithOverflow, HashKeyInt32ShiftLeft, HashKeyInt32ShiftRight,
    HashKeyInt32ShiftRightLogical, HashKeyInt32Subtract, HashKeyInt32SubtractWithOverflow, HashKeyInt32ToBoolean,
    HashKeyInt32ToNumber, HashKeyInt32ToString, HashKeyInt32ToUint8Clamped, HashKeyIntPtrConstant,
    HashKeyIntPtrToBoolean, HashKeyIntPtrToNumber, HashKeyIsolate, HashKeyJSObject, HashKeyJump, HashKeyJumpLoop,
    HashKeyLoadContextSlot, HashKeyLoadContextSlotNoCells, HashKeyLoadDataViewByteLength,
    HashKeyLoadDataViewDataPointer, HashKeyLoadDictionaryField, HashKeyLoadDoubleConstantTypedArrayElement,
    HashKeyLoadDoubleDataViewElement, HashKeyLoadDoubleTypedArrayElement, HashKeyLoadEnumCacheLength,
    HashKeyLoadFixedArrayElement, HashKeyLoadFixedDoubleArrayElement, HashKeyLoadFloat64, HashKeyLoadGlobal,
    HashKeyLoadHoleyFixedDoubleArrayElement, HashKeyLoadInt32, HashKeyLoadInt32DataViewElement,
    HashKeyLoadNamedFromSuperGeneric, HashKeyLoadNamedGeneric, HashKeyLoadSignedIntConstantTypedArrayElement,
    HashKeyLoadSignedIntTypedArrayElement, HashKeyLoadTaggedField, HashKeyLoadTaggedFieldByFieldIndex,
    HashKeyLoadTaggedField_2, HashKeyLoadTypedArrayLength, HashKeyLoadUint32DataViewElement,
    HashKeyLoadUnsignedIntConstantTypedArrayElement, HashKeyLoadUnsignedIntTypedArrayElement, HashKeyLogicalNot,
    HashKeyMajorGCForCompilerTesting, HashKeyMapPrototypeGet, HashKeyMapPrototypeGetInt32Key,
    HashKeyMaybeGrowFastElements, HashKeyMemoryAddress, HashKeyMigrateMapIfNeeded, HashKeyNewConsString,
    HashKeyNodeBase, HashKeyNone, HashKeyNormalPage, HashKeyNumberToString, HashKeyObjectField, HashKeyObjectIsArray,
    HashKeyOpIndex, HashKeyOpIndexPair, HashKeyPackNode, HashKeyPhi, HashKeyPhi_2, HashKeyProcessWasmArgument,
    HashKeyReduceInterruptBudgetForLoop, HashKeyReduceInterruptBudgetForReturn, HashKeyRegisterInput,
    HashKeyRestLength, HashKeyRetain, HashKeyReturn, HashKeyReturnedValue, HashKeyRootConstant,
    HashKeySetContinuationPreservedEmbedderData, HashKeySetKeyedGeneric, HashKeySetNamedGeneric,
    HashKeySetPendingMessage, HashKeySetPrototypeHas, HashKeySmiConstant, HashKeySmiToString,
    HashKeyStoreContextSlotWithWriteBarrier, HashKeyStoreDoubleConstantTypedArrayElement,
    HashKeyStoreDoubleDataViewElement, HashKeyStoreDoubleTypedArrayElement,
    HashKeyStoreFixedArrayElementNoWriteBarrier, HashKeyStoreFixedArrayElementWithWriteBarrier,
    HashKeyStoreFixedDoubleArrayElement, HashKeyStoreFixedDoubleArrayHole, HashKeyStoreFixedHoleyDoubleArrayElement,
    HashKeyStoreFloat64, HashKeyStoreFloat64ContextCell, HashKeyStoreGlobal, HashKeyStoreInArrayLiteralGeneric,
    HashKeyStoreInt32, HashKeyStoreInt32ContextCell, HashKeyStoreInt32DataViewElement,
    HashKeyStoreIntConstantTypedArrayElement, HashKeyStoreIntTypedArrayElement, HashKeyStoreMap,
    HashKeyStoreSmiContextCell, HashKeyStoreTaggedFieldNoWriteBarrier, HashKeyStoreTaggedFieldWithWriteBarrier,
    HashKeyStoreTrustedPointerFieldWithWriteBarrier, HashKeyStringAt, HashKeyStringConcat, HashKeyStringEqual,
    HashKeyStringIndexOf, HashKeyStringLength, HashKeyStringLocaleCompareIntl, HashKeyStringSlice,
    HashKeyStringSubstring, HashKeyStringTagged, HashKeyStringV, HashKeySwitch, HashKeyTaggedCountLeadingZeros,
    HashKeyTaggedEqual, HashKeyTaggedIndexConstant, HashKeyTaggedNotEqual, HashKeyTestInstanceOf, HashKeyTestTypeOf,
    HashKeyTestUndetectable, HashKeyThrow, HashKeyThrowIfNotCallable, HashKeyThrowIfNotSuperConstructor,
    HashKeyThrowReferenceErrorIfTdzHole, HashKeyThrowSuperAlreadyCalledIfNotTdzHole,
    HashKeyThrowSuperNotCalledIfTdzHole, HashKeyToBoolean, HashKeyToBooleanLogicalNot, HashKeyToName,
    HashKeyToNumberOrNumeric, HashKeyToObject, HashKeyToString, HashKeyTransitionAndStoreArrayElement,
    HashKeyTransitionElementsKind, HashKeyTransitionElementsKindOrCheckMap, HashKeyTrap,
    HashKeyTruncateCheckedNumberAsSafeIntToInt32, HashKeyTruncateCheckedNumberOrOddballToInt32,
    HashKeyTruncateFloat64AsSafeIntToInt32, HashKeyTruncateFloat64ToInt32, HashKeyTruncateHoleyFloat64AsSafeIntToInt32,
    HashKeyTruncateHoleyFloat64ToInt32, HashKeyTruncateUint32ToInt32, HashKeyTruncateUnsafeNumberAsSafeIntToInt32,
    HashKeyTruncateUnsafeNumberOrOddballToInt32, HashKeyTrustedConstant, HashKeyTurbofanStaticAssert,
    HashKeyUint32Constant, HashKeyUint32ToNumber, HashKeyUint32ToUint8Clamped, HashKeyUnsafeFloat64ToHoleyFloat64,
    HashKeyUnsafeFloat64ToInt32, HashKeyUnsafeHoleyFloat64ToFloat64, HashKeyUnsafeHoleyFloat64ToInt32,
    HashKeyUnsafeInt32ToUint32, HashKeyUnsafeNumberOrOddballToFloat64, HashKeyUnsafeNumberOrOddballToHoleyFloat64,
    HashKeyUnsafeNumberToFloat64, HashKeyUnsafeSmiTagFloat64, HashKeyUnsafeSmiTagHoleyFloat64,
    HashKeyUnsafeSmiTagInt32, HashKeyUnsafeSmiTagIntPtr, HashKeyUnsafeSmiTagUint32, HashKeyUnsafeSmiUntag,
    HashKeyUnwrapStringWrapper, HashKeyUpdateJSArrayLength, HashKeyValueNode, HashKeyVirtualObject,
    HashKeyVirtualObject_2, HashKeyWeakMapPrototypeGet,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::StringHash;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::TupleMemberPtr;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKeyI32U32, HashKeyI8, HashKeyU16, HashKeyU8,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinterPrintCorpusValueClosure, AggregatePrinterPrintCorpusValueClosure_2,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::str_format::FormatRawSink;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::__bind_front_t;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::parked_scope::ParkedJoinAllClosure;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::boxed_float::Float32;

/// FunctionRef
///
/// An `absl::FunctionRef` is a lightweight wrapper to any invocable object with
/// a compatible signature. Generally, an `absl::FunctionRef` should only be used
/// as an argument type and should be preferred as an argument over a const
/// reference to a `std::function`. `absl::FunctionRef` itself does not allocate,
/// although the wrapped invocable may.
///
/// Example:
///
///   // The following function takes a function callback by const reference
///   bool Visitor(const std::function<void(my_proto&,
///                                         absl::string_view)>& callback);
///
///   // Assuming that the function is not stored or otherwise copied, it can be
///   // replaced by an `absl::FunctionRef`:
///   bool Visitor(absl::FunctionRef<void(my_proto&, absl::string_view)>
///                  callback);
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionRef<T> {
    pub ptr: VoidPtr,
    pub invoker: Option<T>,
}

pub type FunctionRef_2 = FunctionRef<unsafe fn(*mut Status, usize, string_view, usize, *mut string)>;

#[cfg(feature = "v8")]
pub type FunctionRef_3 = FunctionRef<
    unsafe fn(
        *mut MaglevReducerEagerDeoptFrameScope<MaglevGraphBuilder>,
        usize,
        usize,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
    ),
>;

#[cfg(feature = "v8")]
pub type FunctionRef_4 = FunctionRef<
    unsafe fn(
        *mut MaglevReducerLazyDeoptFrameScope<MaglevGraphBuilder>,
        usize,
        usize,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
    ),
>;

#[cfg(feature = "unittests")]
pub type FunctionRef_5 =
    FunctionRef<unsafe fn(usize, usize, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>)>;

impl FunctionRef<unsafe fn(usize, *const ctrl_t, *mut rt::c_void)> {
    /// Internal constructor to supersede the copying constructor
    #[inline]
    pub unsafe fn new_in_place_t_assert_hash_eq_consistent_impl_closure(
        p1: in_place_t,
        f: *const AssertHashEqConsistentImplClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_assert_hash_eq_consistent_impl_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl FunctionRef<unsafe fn(usize, string_view, *const Cord)> {
    #[inline]
    pub unsafe fn new_in_place_t_to_string_closure(p1: in_place_t, f: *mut StatusRepToStringClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_to_string_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_set_code_closure(p1: in_place_t, f: *mut SetCodeClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_set_code_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl<T: Copy> FunctionRef<T> {
    /// Constructs a FunctionRef from any invocable type.
    #[inline]
    pub unsafe fn new<U: Copy, F: Copy>(f: U) -> Self
    where
        Self: New<U, F>,
    {
        <Self as New<U, F>>::new(IN_PLACE, f)
    }
}

impl<T: Copy> FunctionRef<unsafe fn(usize) -> T> {
    /// Call the underlying object.
    #[inline]
    pub unsafe fn call_2(self) -> T { rt::known(self.invoker)(rt::same_bytes(self.ptr)) }
}

impl<T: Copy, U: Copy> FunctionRef<unsafe fn(usize, T) -> U> {
    #[inline]
    pub unsafe fn call_4(self, args: T) -> U { rt::known(self.invoker)(rt::same_bytes(self.ptr), args) }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    FunctionRef<
        unsafe fn(
            *mut T,
            usize,
            usize,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
        ),
    >
{
    #[inline]
    pub unsafe fn call_value_node_js_function_ref(
        ret: *mut T,
        this: Self,
        args: JSFunctionRef,
        args_2: *mut ValueNode,
        args_3: *mut ValueNode,
        args_4: *mut ValueNode,
        args_5: *mut ValueNode,
        args_6: *mut ValueNode,
        args_7: *mut ValueNode,
    ) {
        rt::known(this.invoker)(
            ret,
            rt::same_bytes(this.ptr),
            rt::same_bytes(args),
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }
}

impl<T: Copy, U: Copy> FunctionRef<unsafe fn(usize, T, U)> {
    #[inline]
    pub unsafe fn call(self, args: T, args_2: U) { rt::known(self.invoker)(rt::same_bytes(self.ptr), args, args_2); }
}

impl<T: Copy> FunctionRef<unsafe fn(usize, T)> {
    #[inline]
    pub unsafe fn call_3(self, args: T) { rt::known(self.invoker)(rt::same_bytes(self.ptr), args); }
}

#[cfg(feature = "unittests")]
rt::forward!(FunctionRef_2 as New<*mut ForEachInputClosure, ForEachInputClosure>: new(p1: in_place_t, f: *mut ForEachInputClosure) -> Self = Self::new_in_place_t_for_each_input_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize) -> bool> as New<*mut RunCommandClosure, RunCommandClosure>: new(p1: in_place_t, f: *mut RunCommandClosure) -> Self = FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_run_command_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> bool> as New<*const RetryCustomAllocateClosure, *const RetryCustomAllocateClosure>: new(p1: in_place_t, f: *const RetryCustomAllocateClosure) -> Self = FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_retry_custom_allocate_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> bool> as New<*const ObjectAllocatorOutOfLineAllocateImplClosure, *const ObjectAllocatorOutOfLineAllocateImplClosure>: new(p1: in_place_t, f: *const ObjectAllocatorOutOfLineAllocateImplClosure) -> Self = FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_out_of_line_allocate_impl_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> bool> as New<*const ObjectAllocatorOutOfLineAllocateImplClosure_2, *const ObjectAllocatorOutOfLineAllocateImplClosure_2>: new(p1: in_place_t, f: *const ObjectAllocatorOutOfLineAllocateImplClosure_2) -> Self = FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_out_of_line_allocate_impl_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> bool> as New<*const NewJSDispatchHandleClosure<LocalFactory>, *const NewJSDispatchHandleClosure<LocalFactory>>: new(p1: in_place_t, f: *const NewJSDispatchHandleClosure<LocalFactory>) -> Self = FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_new_js_dispatch_handle_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> bool> as New<*const NewJSDispatchHandleClosure<Factory>, *const NewJSDispatchHandleClosure<Factory>>: new(p1: in_place_t, f: *const NewJSDispatchHandleClosure<Factory>) -> Self = FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_new_js_dispatch_handle_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> bool> as New<*const AllocateRawSlowPathClosure, *const AllocateRawSlowPathClosure>: new(p1: in_place_t, f: *const AllocateRawSlowPathClosure) -> Self = FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_allocate_raw_slow_path_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> bool> as New<*const CollectGarbageWithRetryClosure, *const CollectGarbageWithRetryClosure>: new(p1: in_place_t, f: *const CollectGarbageWithRetryClosure) -> Self = FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_collect_garbage_with_retry_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> bool> as New<*const AllocateExternalBackingStoreClosure, *const AllocateExternalBackingStoreClosure>: new(p1: in_place_t, f: *const AllocateExternalBackingStoreClosure) -> Self = FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_allocate_external_backing_store_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> bool> as New<*const BackingStoreTryAllocateAndPartiallyCommitMemoryClosure, *const BackingStoreTryAllocateAndPartiallyCommitMemoryClosure>: new(p1: in_place_t, f: *const BackingStoreTryAllocateAndPartiallyCommitMemoryClosure) -> Self = FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_try_allocate_and_partially_commit_memory_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> bool> as New<*const BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2, *const BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2>: new(p1: in_place_t, f: *const BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2) -> Self = FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_try_allocate_and_partially_commit_memory_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> bool> as New<*const NewNativeModuleClosure, *const NewNativeModuleClosure>: new(p1: in_place_t, f: *const NewNativeModuleClosure) -> Self = FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_new_native_module_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut ValueNode) -> bool> as New<*const RemovePeeledBodyValuesFromBackedgeKNAsClosure, *const RemovePeeledBodyValuesFromBackedgeKNAsClosure>: new(p1: in_place_t, f: *const RemovePeeledBodyValuesFromBackedgeKNAsClosure) -> Self = FunctionRef::<unsafe fn(usize, *mut ValueNode) -> bool>::new_in_place_t_remove_peeled_body_values_from_backedge_knas_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyHeapObjectHeader, HashKeyHeapObjectHeader>: new(p1: in_place_t, f: *mut HashKeyHeapObjectHeader) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyHeapObjectHeader_2, HashKeyHeapObjectHeader_2>: new(p1: in_place_t, f: *mut HashKeyHeapObjectHeader_2) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_2);
#[cfg(feature = "redline")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBinding, HashKeyBinding>: new(p1: in_place_t, f: *mut HashKeyBinding) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_3);
#[cfg(feature = "redline")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyNode, HashKeyNode>: new(p1: in_place_t, f: *mut HashKeyNode) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyAstRawString, HashKeyAstRawString>: new(p1: in_place_t, f: *mut HashKeyAstRawString) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInstruction, HashKeyInstruction>: new(p1: in_place_t, f: *mut HashKeyInstruction) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_6);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyAllocateOp, HashKeyAllocateOp>: new(p1: in_place_t, f: *mut HashKeyAllocateOp) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_7);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyPackNode, HashKeyPackNode>: new(p1: in_place_t, f: *mut HashKeyPackNode) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_8);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBasicBlock, HashKeyBasicBlock>: new(p1: in_place_t, f: *mut HashKeyBasicBlock) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_9);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyNodeBase, HashKeyNodeBase>: new(p1: in_place_t, f: *mut HashKeyNodeBase) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_10);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyHeapObjectHeader_3, HashKeyHeapObjectHeader_3>: new(p1: in_place_t, f: *mut HashKeyHeapObjectHeader_3) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_11);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyDFAState, HashKeyDFAState>: new(p1: in_place_t, f: *mut HashKeyDFAState) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_12);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyRegexp, HashKeyRegexp>: new(p1: in_place_t, f: *mut HashKeyRegexp) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_13);
#[cfg(feature = "redline")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBinding_2, HashKeyBinding_2>: new(p1: in_place_t, f: *mut HashKeyBinding_2) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_14);
#[cfg(feature = "redline")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyScope, HashKeyScope>: new(p1: in_place_t, f: *mut HashKeyScope) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_15);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyIsolate, HashKeyIsolate>: new(p1: in_place_t, f: *mut HashKeyIsolate) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_16);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyNormalPage, HashKeyNormalPage>: new(p1: in_place_t, f: *mut HashKeyNormalPage) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_17);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBlock, HashKeyBlock>: new(p1: in_place_t, f: *mut HashKeyBlock) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_18);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBasicBlock_2, HashKeyBasicBlock_2>: new(p1: in_place_t, f: *mut HashKeyBasicBlock_2) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_19);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyDeoptFrame, HashKeyDeoptFrame>: new(p1: in_place_t, f: *mut HashKeyDeoptFrame) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_20);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInlinedAllocation, HashKeyInlinedAllocation>: new(p1: in_place_t, f: *mut HashKeyInlinedAllocation) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_21);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadTaggedField, HashKeyLoadTaggedField>: new(p1: in_place_t, f: *mut HashKeyLoadTaggedField) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_22);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyAbort, HashKeyAbort>: new(p1: in_place_t, f: *mut HashKeyAbort) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_23);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyAllocateElementsArray, HashKeyAllocateElementsArray>: new(p1: in_place_t, f: *mut HashKeyAllocateElementsArray) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_24);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyAllocationBlock, HashKeyAllocationBlock>: new(p1: in_place_t, f: *mut HashKeyAllocationBlock) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_25);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyArgumentsElements, HashKeyArgumentsElements>: new(p1: in_place_t, f: *mut HashKeyArgumentsElements) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_26);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyArgumentsLength, HashKeyArgumentsLength>: new(p1: in_place_t, f: *mut HashKeyArgumentsLength) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_27);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyAssertInt32, HashKeyAssertInt32>: new(p1: in_place_t, f: *mut HashKeyAssertInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_28);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyAssertPeeled, HashKeyAssertPeeled>: new(p1: in_place_t, f: *mut HashKeyAssertPeeled) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_29);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyAssertRangeFloat64, HashKeyAssertRangeFloat64>: new(p1: in_place_t, f: *mut HashKeyAssertRangeFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_30);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyAssertRangeInt32, HashKeyAssertRangeInt32>: new(p1: in_place_t, f: *mut HashKeyAssertRangeInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_31);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyAssumeMap, HashKeyAssumeMap>: new(p1: in_place_t, f: *mut HashKeyAssumeMap) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_32);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyAssumeType, HashKeyAssumeType>: new(p1: in_place_t, f: *mut HashKeyAssumeType) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_33);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBigIntBinaryOperation, HashKeyBigIntBinaryOperation>: new(p1: in_place_t, f: *mut HashKeyBigIntBinaryOperation) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_34);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBigIntCompare, HashKeyBigIntCompare>: new(p1: in_place_t, f: *mut HashKeyBigIntCompare) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_35);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBigIntNegate, HashKeyBigIntNegate>: new(p1: in_place_t, f: *mut HashKeyBigIntNegate) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_36);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBranchIfFloat64Compare, HashKeyBranchIfFloat64Compare>: new(p1: in_place_t, f: *mut HashKeyBranchIfFloat64Compare) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_37);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBranchIfFloat64IsHole, HashKeyBranchIfFloat64IsHole>: new(p1: in_place_t, f: *mut HashKeyBranchIfFloat64IsHole) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_38);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBranchIfFloat64IsUndefinedOrHole, HashKeyBranchIfFloat64IsUndefinedOrHole>: new(p1: in_place_t, f: *mut HashKeyBranchIfFloat64IsUndefinedOrHole) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_39);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBranchIfFloat64ToBooleanTrue, HashKeyBranchIfFloat64ToBooleanTrue>: new(p1: in_place_t, f: *mut HashKeyBranchIfFloat64ToBooleanTrue) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_40);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBranchIfHoleyFloat64ToBooleanTrue, HashKeyBranchIfHoleyFloat64ToBooleanTrue>: new(p1: in_place_t, f: *mut HashKeyBranchIfHoleyFloat64ToBooleanTrue) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_41);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBranchIfInt32BitwiseAndNonZero, HashKeyBranchIfInt32BitwiseAndNonZero>: new(p1: in_place_t, f: *mut HashKeyBranchIfInt32BitwiseAndNonZero) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_42);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBranchIfInt32Compare, HashKeyBranchIfInt32Compare>: new(p1: in_place_t, f: *mut HashKeyBranchIfInt32Compare) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_43);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBranchIfInt32ToBooleanTrue, HashKeyBranchIfInt32ToBooleanTrue>: new(p1: in_place_t, f: *mut HashKeyBranchIfInt32ToBooleanTrue) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_44);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBranchIfIntPtrToBooleanTrue, HashKeyBranchIfIntPtrToBooleanTrue>: new(p1: in_place_t, f: *mut HashKeyBranchIfIntPtrToBooleanTrue) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_45);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBranchIfJSReceiver, HashKeyBranchIfJSReceiver>: new(p1: in_place_t, f: *mut HashKeyBranchIfJSReceiver) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_46);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBranchIfReferenceEqual, HashKeyBranchIfReferenceEqual>: new(p1: in_place_t, f: *mut HashKeyBranchIfReferenceEqual) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_47);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBranchIfRootConstant, HashKeyBranchIfRootConstant>: new(p1: in_place_t, f: *mut HashKeyBranchIfRootConstant) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_48);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBranchIfSmi, HashKeyBranchIfSmi>: new(p1: in_place_t, f: *mut HashKeyBranchIfSmi) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_49);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBranchIfToBooleanTrue, HashKeyBranchIfToBooleanTrue>: new(p1: in_place_t, f: *mut HashKeyBranchIfToBooleanTrue) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_50);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBranchIfTypedArrayBounds, HashKeyBranchIfTypedArrayBounds>: new(p1: in_place_t, f: *mut HashKeyBranchIfTypedArrayBounds) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_51);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBranchIfUint32Compare, HashKeyBranchIfUint32Compare>: new(p1: in_place_t, f: *mut HashKeyBranchIfUint32Compare) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_52);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBranchIfUndefinedOrNull, HashKeyBranchIfUndefinedOrNull>: new(p1: in_place_t, f: *mut HashKeyBranchIfUndefinedOrNull) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_53);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBranchIfUndetectable, HashKeyBranchIfUndetectable>: new(p1: in_place_t, f: *mut HashKeyBranchIfUndetectable) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_54);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBuiltinStringFromCharCode, HashKeyBuiltinStringFromCharCode>: new(p1: in_place_t, f: *mut HashKeyBuiltinStringFromCharCode) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_55);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt, HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt>: new(p1: in_place_t, f: *mut HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_56);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCall, HashKeyCall>: new(p1: in_place_t, f: *mut HashKeyCall) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_57);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCallBuiltin, HashKeyCallBuiltin>: new(p1: in_place_t, f: *mut HashKeyCallBuiltin) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_58);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCallForwardVarargs, HashKeyCallForwardVarargs>: new(p1: in_place_t, f: *mut HashKeyCallForwardVarargs) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_59);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCallKnownApiFunction, HashKeyCallKnownApiFunction>: new(p1: in_place_t, f: *mut HashKeyCallKnownApiFunction) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_60);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCallKnownBuiltin, HashKeyCallKnownBuiltin>: new(p1: in_place_t, f: *mut HashKeyCallKnownBuiltin) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_61);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCallKnownJSFunction, HashKeyCallKnownJSFunction>: new(p1: in_place_t, f: *mut HashKeyCallKnownJSFunction) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_62);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCallRuntime, HashKeyCallRuntime>: new(p1: in_place_t, f: *mut HashKeyCallRuntime) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_63);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCallSelf, HashKeyCallSelf>: new(p1: in_place_t, f: *mut HashKeyCallSelf) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_64);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCallWithArrayLike, HashKeyCallWithArrayLike>: new(p1: in_place_t, f: *mut HashKeyCallWithArrayLike) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_65);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCallWithSpread, HashKeyCallWithSpread>: new(p1: in_place_t, f: *mut HashKeyCallWithSpread) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_66);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyChangeFloat64ToHoleyFloat64, HashKeyChangeFloat64ToHoleyFloat64>: new(p1: in_place_t, f: *mut HashKeyChangeFloat64ToHoleyFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_67);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyChangeInt32ToFloat64, HashKeyChangeInt32ToFloat64>: new(p1: in_place_t, f: *mut HashKeyChangeInt32ToFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_68);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyChangeInt32ToHoleyFloat64, HashKeyChangeInt32ToHoleyFloat64>: new(p1: in_place_t, f: *mut HashKeyChangeInt32ToHoleyFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_69);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyChangeIntPtrToFloat64, HashKeyChangeIntPtrToFloat64>: new(p1: in_place_t, f: *mut HashKeyChangeIntPtrToFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_70);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyChangeUint32ToFloat64, HashKeyChangeUint32ToFloat64>: new(p1: in_place_t, f: *mut HashKeyChangeUint32ToFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_71);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyChangeUint32ToHoleyFloat64, HashKeyChangeUint32ToHoleyFloat64>: new(p1: in_place_t, f: *mut HashKeyChangeUint32ToHoleyFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_72);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckCacheIndicesNotCleared, HashKeyCheckCacheIndicesNotCleared>: new(p1: in_place_t, f: *mut HashKeyCheckCacheIndicesNotCleared) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_73);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckConstructResult, HashKeyCheckConstructResult>: new(p1: in_place_t, f: *mut HashKeyCheckConstructResult) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_74);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckDerivedConstructResult, HashKeyCheckDerivedConstructResult>: new(p1: in_place_t, f: *mut HashKeyCheckDerivedConstructResult) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_75);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckDetectableCallable, HashKeyCheckDetectableCallable>: new(p1: in_place_t, f: *mut HashKeyCheckDetectableCallable) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_76);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckDynamicValue, HashKeyCheckDynamicValue>: new(p1: in_place_t, f: *mut HashKeyCheckDynamicValue) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_77);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckFloat64IsSmi, HashKeyCheckFloat64IsSmi>: new(p1: in_place_t, f: *mut HashKeyCheckFloat64IsSmi) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_78);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckFloat64SameValue, HashKeyCheckFloat64SameValue>: new(p1: in_place_t, f: *mut HashKeyCheckFloat64SameValue) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_79);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckHeapObject, HashKeyCheckHeapObject>: new(p1: in_place_t, f: *mut HashKeyCheckHeapObject) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_80);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckHoleyFloat64IsSmi, HashKeyCheckHoleyFloat64IsSmi>: new(p1: in_place_t, f: *mut HashKeyCheckHoleyFloat64IsSmi) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_81);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckHoleyFloat64NotHoleOrUndefined, HashKeyCheckHoleyFloat64NotHoleOrUndefined>: new(p1: in_place_t, f: *mut HashKeyCheckHoleyFloat64NotHoleOrUndefined) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_82);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckHomomorphicMap, HashKeyCheckHomomorphicMap>: new(p1: in_place_t, f: *mut HashKeyCheckHomomorphicMap) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_83);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckInstanceType, HashKeyCheckInstanceType>: new(p1: in_place_t, f: *mut HashKeyCheckInstanceType) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_84);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckInt32Condition, HashKeyCheckInt32Condition>: new(p1: in_place_t, f: *mut HashKeyCheckInt32Condition) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_85);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckInt32IsSmi, HashKeyCheckInt32IsSmi>: new(p1: in_place_t, f: *mut HashKeyCheckInt32IsSmi) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_86);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckIntPtrIsSmi, HashKeyCheckIntPtrIsSmi>: new(p1: in_place_t, f: *mut HashKeyCheckIntPtrIsSmi) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_87);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckJSDataViewBounds, HashKeyCheckJSDataViewBounds>: new(p1: in_place_t, f: *mut HashKeyCheckJSDataViewBounds) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_88);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckJSReceiverOrNullOrUndefined, HashKeyCheckJSReceiverOrNullOrUndefined>: new(p1: in_place_t, f: *mut HashKeyCheckJSReceiverOrNullOrUndefined) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_89);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckMaglevType, HashKeyCheckMaglevType>: new(p1: in_place_t, f: *mut HashKeyCheckMaglevType) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_90);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckMaps, HashKeyCheckMaps>: new(p1: in_place_t, f: *mut HashKeyCheckMaps) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_91);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckMapsWithAlreadyLoadedMap, HashKeyCheckMapsWithAlreadyLoadedMap>: new(p1: in_place_t, f: *mut HashKeyCheckMapsWithAlreadyLoadedMap) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_92);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckMapsWithMigration, HashKeyCheckMapsWithMigration>: new(p1: in_place_t, f: *mut HashKeyCheckMapsWithMigration) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_93);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckMapsWithMigrationAndDeopt, HashKeyCheckMapsWithMigrationAndDeopt>: new(p1: in_place_t, f: *mut HashKeyCheckMapsWithMigrationAndDeopt) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_94);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckNotHole, HashKeyCheckNotHole>: new(p1: in_place_t, f: *mut HashKeyCheckNotHole) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_95);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckNotUndefined, HashKeyCheckNotUndefined>: new(p1: in_place_t, f: *mut HashKeyCheckNotUndefined) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_96);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckNumber, HashKeyCheckNumber>: new(p1: in_place_t, f: *mut HashKeyCheckNumber) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_97);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckSmi, HashKeyCheckSmi>: new(p1: in_place_t, f: *mut HashKeyCheckSmi) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_98);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckString, HashKeyCheckString>: new(p1: in_place_t, f: *mut HashKeyCheckString) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_99);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckStringOrOddball, HashKeyCheckStringOrOddball>: new(p1: in_place_t, f: *mut HashKeyCheckStringOrOddball) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_100);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckStringOrStringWrapper, HashKeyCheckStringOrStringWrapper>: new(p1: in_place_t, f: *mut HashKeyCheckStringOrStringWrapper) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_101);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckSymbol, HashKeyCheckSymbol>: new(p1: in_place_t, f: *mut HashKeyCheckSymbol) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_102);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckTypedArrayBounds, HashKeyCheckTypedArrayBounds>: new(p1: in_place_t, f: *mut HashKeyCheckTypedArrayBounds) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_103);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckTypedArrayValid, HashKeyCheckTypedArrayValid>: new(p1: in_place_t, f: *mut HashKeyCheckTypedArrayValid) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_104);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckUint32IsSmi, HashKeyCheckUint32IsSmi>: new(p1: in_place_t, f: *mut HashKeyCheckUint32IsSmi) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_105);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckValue, HashKeyCheckValue>: new(p1: in_place_t, f: *mut HashKeyCheckValue) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_106);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckValueEqualsInt32, HashKeyCheckValueEqualsInt32>: new(p1: in_place_t, f: *mut HashKeyCheckValueEqualsInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_107);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckValueEqualsString, HashKeyCheckValueEqualsString>: new(p1: in_place_t, f: *mut HashKeyCheckValueEqualsString) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_108);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedFloat64ToInt32, HashKeyCheckedFloat64ToInt32>: new(p1: in_place_t, f: *mut HashKeyCheckedFloat64ToInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_109);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedFloat64ToSmiSizedInt32, HashKeyCheckedFloat64ToSmiSizedInt32>: new(p1: in_place_t, f: *mut HashKeyCheckedFloat64ToSmiSizedInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_110);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedFloat64ToUint32, HashKeyCheckedFloat64ToUint32>: new(p1: in_place_t, f: *mut HashKeyCheckedFloat64ToUint32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_111);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedHoleyFloat64ToFloat64, HashKeyCheckedHoleyFloat64ToFloat64>: new(p1: in_place_t, f: *mut HashKeyCheckedHoleyFloat64ToFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_112);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedHoleyFloat64ToInt32, HashKeyCheckedHoleyFloat64ToInt32>: new(p1: in_place_t, f: *mut HashKeyCheckedHoleyFloat64ToInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_113);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedHoleyFloat64ToSmiSizedInt32, HashKeyCheckedHoleyFloat64ToSmiSizedInt32>: new(p1: in_place_t, f: *mut HashKeyCheckedHoleyFloat64ToSmiSizedInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_114);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedHoleyFloat64ToUint32, HashKeyCheckedHoleyFloat64ToUint32>: new(p1: in_place_t, f: *mut HashKeyCheckedHoleyFloat64ToUint32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_115);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedInt32ToUint32, HashKeyCheckedInt32ToUint32>: new(p1: in_place_t, f: *mut HashKeyCheckedInt32ToUint32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_116);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedIntPtrToInt32, HashKeyCheckedIntPtrToInt32>: new(p1: in_place_t, f: *mut HashKeyCheckedIntPtrToInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_117);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedIntPtrToUint32, HashKeyCheckedIntPtrToUint32>: new(p1: in_place_t, f: *mut HashKeyCheckedIntPtrToUint32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_118);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedInternalizedString, HashKeyCheckedInternalizedString>: new(p1: in_place_t, f: *mut HashKeyCheckedInternalizedString) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_119);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedNumberOrOddballToFloat64, HashKeyCheckedNumberOrOddballToFloat64>: new(p1: in_place_t, f: *mut HashKeyCheckedNumberOrOddballToFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_120);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedNumberOrOddballToHoleyFloat64, HashKeyCheckedNumberOrOddballToHoleyFloat64>: new(p1: in_place_t, f: *mut HashKeyCheckedNumberOrOddballToHoleyFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_121);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedNumberOrOddballToUint8Clamped, HashKeyCheckedNumberOrOddballToUint8Clamped>: new(p1: in_place_t, f: *mut HashKeyCheckedNumberOrOddballToUint8Clamped) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_122);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedNumberToFloat64, HashKeyCheckedNumberToFloat64>: new(p1: in_place_t, f: *mut HashKeyCheckedNumberToFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_123);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedNumberToInt32, HashKeyCheckedNumberToInt32>: new(p1: in_place_t, f: *mut HashKeyCheckedNumberToInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_124);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedObjectToIndex, HashKeyCheckedObjectToIndex>: new(p1: in_place_t, f: *mut HashKeyCheckedObjectToIndex) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_125);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedSmiDecrement, HashKeyCheckedSmiDecrement>: new(p1: in_place_t, f: *mut HashKeyCheckedSmiDecrement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_126);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedSmiIncrement, HashKeyCheckedSmiIncrement>: new(p1: in_place_t, f: *mut HashKeyCheckedSmiIncrement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_127);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedSmiSizedInt32, HashKeyCheckedSmiSizedInt32>: new(p1: in_place_t, f: *mut HashKeyCheckedSmiSizedInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_128);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedSmiTagFloat64, HashKeyCheckedSmiTagFloat64>: new(p1: in_place_t, f: *mut HashKeyCheckedSmiTagFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_129);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedSmiTagHoleyFloat64, HashKeyCheckedSmiTagHoleyFloat64>: new(p1: in_place_t, f: *mut HashKeyCheckedSmiTagHoleyFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_130);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedSmiTagInt32, HashKeyCheckedSmiTagInt32>: new(p1: in_place_t, f: *mut HashKeyCheckedSmiTagInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_131);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedSmiTagIntPtr, HashKeyCheckedSmiTagIntPtr>: new(p1: in_place_t, f: *mut HashKeyCheckedSmiTagIntPtr) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_132);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedSmiTagUint32, HashKeyCheckedSmiTagUint32>: new(p1: in_place_t, f: *mut HashKeyCheckedSmiTagUint32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_133);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedSmiUntag, HashKeyCheckedSmiUntag>: new(p1: in_place_t, f: *mut HashKeyCheckedSmiUntag) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_134);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckedUint32ToInt32, HashKeyCheckedUint32ToInt32>: new(p1: in_place_t, f: *mut HashKeyCheckedUint32ToInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_135);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCheckpointedJump, HashKeyCheckpointedJump>: new(p1: in_place_t, f: *mut HashKeyCheckpointedJump) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_136);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyConsStringMap, HashKeyConsStringMap>: new(p1: in_place_t, f: *mut HashKeyConsStringMap) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_137);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyConstantGapMove, HashKeyConstantGapMove>: new(p1: in_place_t, f: *mut HashKeyConstantGapMove) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_138);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyConstruct, HashKeyConstruct>: new(p1: in_place_t, f: *mut HashKeyConstruct) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_139);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyConstructForwardVarargs, HashKeyConstructForwardVarargs>: new(p1: in_place_t, f: *mut HashKeyConstructForwardVarargs) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_140);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyConstructWithSpread, HashKeyConstructWithSpread>: new(p1: in_place_t, f: *mut HashKeyConstructWithSpread) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_141);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyConvertHoleToUndefined, HashKeyConvertHoleToUndefined>: new(p1: in_place_t, f: *mut HashKeyConvertHoleToUndefined) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_142);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyConvertReceiver, HashKeyConvertReceiver>: new(p1: in_place_t, f: *mut HashKeyConvertReceiver) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_143);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCreateArrayLiteral, HashKeyCreateArrayLiteral>: new(p1: in_place_t, f: *mut HashKeyCreateArrayLiteral) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_144);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCreateClosure, HashKeyCreateClosure>: new(p1: in_place_t, f: *mut HashKeyCreateClosure) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_145);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCreateFastArrayElements, HashKeyCreateFastArrayElements>: new(p1: in_place_t, f: *mut HashKeyCreateFastArrayElements) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_146);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCreateFunctionContext, HashKeyCreateFunctionContext>: new(p1: in_place_t, f: *mut HashKeyCreateFunctionContext) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_147);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCreateObjectLiteral, HashKeyCreateObjectLiteral>: new(p1: in_place_t, f: *mut HashKeyCreateObjectLiteral) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_148);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCreateRegExpLiteral, HashKeyCreateRegExpLiteral>: new(p1: in_place_t, f: *mut HashKeyCreateRegExpLiteral) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_149);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCreateShallowArrayLiteral, HashKeyCreateShallowArrayLiteral>: new(p1: in_place_t, f: *mut HashKeyCreateShallowArrayLiteral) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_150);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCreateShallowObjectLiteral, HashKeyCreateShallowObjectLiteral>: new(p1: in_place_t, f: *mut HashKeyCreateShallowObjectLiteral) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_151);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyDead, HashKeyDead>: new(p1: in_place_t, f: *mut HashKeyDead) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_152);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyDeadValue, HashKeyDeadValue>: new(p1: in_place_t, f: *mut HashKeyDeadValue) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_153);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyDebugBreak, HashKeyDebugBreak>: new(p1: in_place_t, f: *mut HashKeyDebugBreak) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_154);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyDefineKeyedOwnGeneric, HashKeyDefineKeyedOwnGeneric>: new(p1: in_place_t, f: *mut HashKeyDefineKeyedOwnGeneric) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_155);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyDefineNamedOwnGeneric, HashKeyDefineNamedOwnGeneric>: new(p1: in_place_t, f: *mut HashKeyDefineNamedOwnGeneric) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_156);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyDeleteProperty, HashKeyDeleteProperty>: new(p1: in_place_t, f: *mut HashKeyDeleteProperty) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_157);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyDeopt, HashKeyDeopt>: new(p1: in_place_t, f: *mut HashKeyDeopt) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_158);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyEnsureWritableFastElements, HashKeyEnsureWritableFastElements>: new(p1: in_place_t, f: *mut HashKeyEnsureWritableFastElements) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_159);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyExtendPropertiesBackingStore, HashKeyExtendPropertiesBackingStore>: new(p1: in_place_t, f: *mut HashKeyExtendPropertiesBackingStore) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_160);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFastCreateClosure, HashKeyFastCreateClosure>: new(p1: in_place_t, f: *mut HashKeyFastCreateClosure) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_161);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64Abs, HashKeyFloat64Abs>: new(p1: in_place_t, f: *mut HashKeyFloat64Abs) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_162);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64Add, HashKeyFloat64Add>: new(p1: in_place_t, f: *mut HashKeyFloat64Add) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_163);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64Compare, HashKeyFloat64Compare>: new(p1: in_place_t, f: *mut HashKeyFloat64Compare) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_164);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64Constant, HashKeyFloat64Constant>: new(p1: in_place_t, f: *mut HashKeyFloat64Constant) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_165);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64CountLeadingZeros, HashKeyFloat64CountLeadingZeros>: new(p1: in_place_t, f: *mut HashKeyFloat64CountLeadingZeros) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_166);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64Divide, HashKeyFloat64Divide>: new(p1: in_place_t, f: *mut HashKeyFloat64Divide) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_167);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64Exponentiate, HashKeyFloat64Exponentiate>: new(p1: in_place_t, f: *mut HashKeyFloat64Exponentiate) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_168);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64Ieee754Binary, HashKeyFloat64Ieee754Binary>: new(p1: in_place_t, f: *mut HashKeyFloat64Ieee754Binary) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_169);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64Ieee754Unary, HashKeyFloat64Ieee754Unary>: new(p1: in_place_t, f: *mut HashKeyFloat64Ieee754Unary) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_170);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64Max, HashKeyFloat64Max>: new(p1: in_place_t, f: *mut HashKeyFloat64Max) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_171);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64Min, HashKeyFloat64Min>: new(p1: in_place_t, f: *mut HashKeyFloat64Min) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_172);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64Modulus, HashKeyFloat64Modulus>: new(p1: in_place_t, f: *mut HashKeyFloat64Modulus) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_173);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64Multiply, HashKeyFloat64Multiply>: new(p1: in_place_t, f: *mut HashKeyFloat64Multiply) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_174);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64Negate, HashKeyFloat64Negate>: new(p1: in_place_t, f: *mut HashKeyFloat64Negate) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_175);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64Round, HashKeyFloat64Round>: new(p1: in_place_t, f: *mut HashKeyFloat64Round) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_176);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64RoundToFloat32, HashKeyFloat64RoundToFloat32>: new(p1: in_place_t, f: *mut HashKeyFloat64RoundToFloat32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_177);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64SameValue, HashKeyFloat64SameValue>: new(p1: in_place_t, f: *mut HashKeyFloat64SameValue) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_178);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64SpeculateSafeAdd, HashKeyFloat64SpeculateSafeAdd>: new(p1: in_place_t, f: *mut HashKeyFloat64SpeculateSafeAdd) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_179);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64Sqrt, HashKeyFloat64Sqrt>: new(p1: in_place_t, f: *mut HashKeyFloat64Sqrt) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_180);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64Subtract, HashKeyFloat64Subtract>: new(p1: in_place_t, f: *mut HashKeyFloat64Subtract) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_181);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64ToBoolean, HashKeyFloat64ToBoolean>: new(p1: in_place_t, f: *mut HashKeyFloat64ToBoolean) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_182);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64ToSilencedFloat64, HashKeyFloat64ToSilencedFloat64>: new(p1: in_place_t, f: *mut HashKeyFloat64ToSilencedFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_183);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64ToString, HashKeyFloat64ToString>: new(p1: in_place_t, f: *mut HashKeyFloat64ToString) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_184);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64ToTagged, HashKeyFloat64ToTagged>: new(p1: in_place_t, f: *mut HashKeyFloat64ToTagged) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_185);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFloat64ToUint8Clamped, HashKeyFloat64ToUint8Clamped>: new(p1: in_place_t, f: *mut HashKeyFloat64ToUint8Clamped) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_186);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyForInNext, HashKeyForInNext>: new(p1: in_place_t, f: *mut HashKeyForInNext) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_187);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyForInPrepare, HashKeyForInPrepare>: new(p1: in_place_t, f: *mut HashKeyForInPrepare) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_188);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFulfillPromise, HashKeyFulfillPromise>: new(p1: in_place_t, f: *mut HashKeyFulfillPromise) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_189);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFunctionEntryStackCheck, HashKeyFunctionEntryStackCheck>: new(p1: in_place_t, f: *mut HashKeyFunctionEntryStackCheck) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_190);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGapMove, HashKeyGapMove>: new(p1: in_place_t, f: *mut HashKeyGapMove) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_191);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGeneratorRestoreRegister, HashKeyGeneratorRestoreRegister>: new(p1: in_place_t, f: *mut HashKeyGeneratorRestoreRegister) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_192);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGeneratorStore, HashKeyGeneratorStore>: new(p1: in_place_t, f: *mut HashKeyGeneratorStore) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_193);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericAdd, HashKeyGenericAdd>: new(p1: in_place_t, f: *mut HashKeyGenericAdd) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_194);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericBitwiseAnd, HashKeyGenericBitwiseAnd>: new(p1: in_place_t, f: *mut HashKeyGenericBitwiseAnd) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_195);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericBitwiseNot, HashKeyGenericBitwiseNot>: new(p1: in_place_t, f: *mut HashKeyGenericBitwiseNot) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_196);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericBitwiseOr, HashKeyGenericBitwiseOr>: new(p1: in_place_t, f: *mut HashKeyGenericBitwiseOr) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_197);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericBitwiseXor, HashKeyGenericBitwiseXor>: new(p1: in_place_t, f: *mut HashKeyGenericBitwiseXor) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_198);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericDecrement, HashKeyGenericDecrement>: new(p1: in_place_t, f: *mut HashKeyGenericDecrement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_199);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericDivide, HashKeyGenericDivide>: new(p1: in_place_t, f: *mut HashKeyGenericDivide) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_200);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericEqual, HashKeyGenericEqual>: new(p1: in_place_t, f: *mut HashKeyGenericEqual) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_201);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericExponentiate, HashKeyGenericExponentiate>: new(p1: in_place_t, f: *mut HashKeyGenericExponentiate) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_202);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericGreaterThan, HashKeyGenericGreaterThan>: new(p1: in_place_t, f: *mut HashKeyGenericGreaterThan) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_203);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericGreaterThanOrEqual, HashKeyGenericGreaterThanOrEqual>: new(p1: in_place_t, f: *mut HashKeyGenericGreaterThanOrEqual) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_204);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericIncrement, HashKeyGenericIncrement>: new(p1: in_place_t, f: *mut HashKeyGenericIncrement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_205);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericLessThan, HashKeyGenericLessThan>: new(p1: in_place_t, f: *mut HashKeyGenericLessThan) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_206);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericLessThanOrEqual, HashKeyGenericLessThanOrEqual>: new(p1: in_place_t, f: *mut HashKeyGenericLessThanOrEqual) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_207);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericModulus, HashKeyGenericModulus>: new(p1: in_place_t, f: *mut HashKeyGenericModulus) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_208);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericMultiply, HashKeyGenericMultiply>: new(p1: in_place_t, f: *mut HashKeyGenericMultiply) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_209);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericNegate, HashKeyGenericNegate>: new(p1: in_place_t, f: *mut HashKeyGenericNegate) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_210);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericShiftLeft, HashKeyGenericShiftLeft>: new(p1: in_place_t, f: *mut HashKeyGenericShiftLeft) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_211);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericShiftRight, HashKeyGenericShiftRight>: new(p1: in_place_t, f: *mut HashKeyGenericShiftRight) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_212);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericShiftRightLogical, HashKeyGenericShiftRightLogical>: new(p1: in_place_t, f: *mut HashKeyGenericShiftRightLogical) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_213);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericStrictEqual, HashKeyGenericStrictEqual>: new(p1: in_place_t, f: *mut HashKeyGenericStrictEqual) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_214);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGenericSubtract, HashKeyGenericSubtract>: new(p1: in_place_t, f: *mut HashKeyGenericSubtract) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_215);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGetContinuationPreservedEmbedderData, HashKeyGetContinuationPreservedEmbedderData>: new(p1: in_place_t, f: *mut HashKeyGetContinuationPreservedEmbedderData) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_216);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGetIterator, HashKeyGetIterator>: new(p1: in_place_t, f: *mut HashKeyGetIterator) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_217);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGetKeyedGeneric, HashKeyGetKeyedGeneric>: new(p1: in_place_t, f: *mut HashKeyGetKeyedGeneric) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_218);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGetSecondReturnedValue, HashKeyGetSecondReturnedValue>: new(p1: in_place_t, f: *mut HashKeyGetSecondReturnedValue) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_219);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyGetTemplateObject, HashKeyGetTemplateObject>: new(p1: in_place_t, f: *mut HashKeyGetTemplateObject) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_220);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyHandleNoHeapWritesInterrupt, HashKeyHandleNoHeapWritesInterrupt>: new(p1: in_place_t, f: *mut HashKeyHandleNoHeapWritesInterrupt) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_221);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyHasInPrototypeChain, HashKeyHasInPrototypeChain>: new(p1: in_place_t, f: *mut HashKeyHasInPrototypeChain) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_222);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyHeapConstant, HashKeyHeapConstant>: new(p1: in_place_t, f: *mut HashKeyHeapConstant) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_223);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyHoleyFloat64Constant, HashKeyHoleyFloat64Constant>: new(p1: in_place_t, f: *mut HashKeyHoleyFloat64Constant) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_224);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyHoleyFloat64IsUndefinedOrHole, HashKeyHoleyFloat64IsUndefinedOrHole>: new(p1: in_place_t, f: *mut HashKeyHoleyFloat64IsUndefinedOrHole) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_225);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyHoleyFloat64ToTagged, HashKeyHoleyFloat64ToTagged>: new(p1: in_place_t, f: *mut HashKeyHoleyFloat64ToTagged) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_226);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyIdentity, HashKeyIdentity>: new(p1: in_place_t, f: *mut HashKeyIdentity) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_227);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInitialValue, HashKeyInitialValue>: new(p1: in_place_t, f: *mut HashKeyInitialValue) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_228);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32AbsWithOverflow, HashKeyInt32AbsWithOverflow>: new(p1: in_place_t, f: *mut HashKeyInt32AbsWithOverflow) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_229);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32Add, HashKeyInt32Add>: new(p1: in_place_t, f: *mut HashKeyInt32Add) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_230);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32AddWithOverflow, HashKeyInt32AddWithOverflow>: new(p1: in_place_t, f: *mut HashKeyInt32AddWithOverflow) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_231);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32BitwiseAnd, HashKeyInt32BitwiseAnd>: new(p1: in_place_t, f: *mut HashKeyInt32BitwiseAnd) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_232);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32BitwiseNot, HashKeyInt32BitwiseNot>: new(p1: in_place_t, f: *mut HashKeyInt32BitwiseNot) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_233);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32BitwiseOr, HashKeyInt32BitwiseOr>: new(p1: in_place_t, f: *mut HashKeyInt32BitwiseOr) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_234);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32BitwiseXor, HashKeyInt32BitwiseXor>: new(p1: in_place_t, f: *mut HashKeyInt32BitwiseXor) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_235);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32Compare, HashKeyInt32Compare>: new(p1: in_place_t, f: *mut HashKeyInt32Compare) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_236);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32Constant, HashKeyInt32Constant>: new(p1: in_place_t, f: *mut HashKeyInt32Constant) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_237);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32CountLeadingZeros, HashKeyInt32CountLeadingZeros>: new(p1: in_place_t, f: *mut HashKeyInt32CountLeadingZeros) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_238);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32Decrement, HashKeyInt32Decrement>: new(p1: in_place_t, f: *mut HashKeyInt32Decrement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_239);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32DecrementWithOverflow, HashKeyInt32DecrementWithOverflow>: new(p1: in_place_t, f: *mut HashKeyInt32DecrementWithOverflow) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_240);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32Divide, HashKeyInt32Divide>: new(p1: in_place_t, f: *mut HashKeyInt32Divide) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_241);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32DivideWithOverflow, HashKeyInt32DivideWithOverflow>: new(p1: in_place_t, f: *mut HashKeyInt32DivideWithOverflow) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_242);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32Increment, HashKeyInt32Increment>: new(p1: in_place_t, f: *mut HashKeyInt32Increment) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_243);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32IncrementWithOverflow, HashKeyInt32IncrementWithOverflow>: new(p1: in_place_t, f: *mut HashKeyInt32IncrementWithOverflow) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_244);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32ModulusWithOverflow, HashKeyInt32ModulusWithOverflow>: new(p1: in_place_t, f: *mut HashKeyInt32ModulusWithOverflow) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_245);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32Multiply, HashKeyInt32Multiply>: new(p1: in_place_t, f: *mut HashKeyInt32Multiply) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_246);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32MultiplyOverflownBits, HashKeyInt32MultiplyOverflownBits>: new(p1: in_place_t, f: *mut HashKeyInt32MultiplyOverflownBits) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_247);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32MultiplyWithOverflow, HashKeyInt32MultiplyWithOverflow>: new(p1: in_place_t, f: *mut HashKeyInt32MultiplyWithOverflow) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_248);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32NegateWithOverflow, HashKeyInt32NegateWithOverflow>: new(p1: in_place_t, f: *mut HashKeyInt32NegateWithOverflow) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_249);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32ShiftLeft, HashKeyInt32ShiftLeft>: new(p1: in_place_t, f: *mut HashKeyInt32ShiftLeft) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_250);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32ShiftRight, HashKeyInt32ShiftRight>: new(p1: in_place_t, f: *mut HashKeyInt32ShiftRight) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_251);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32ShiftRightLogical, HashKeyInt32ShiftRightLogical>: new(p1: in_place_t, f: *mut HashKeyInt32ShiftRightLogical) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_252);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32Subtract, HashKeyInt32Subtract>: new(p1: in_place_t, f: *mut HashKeyInt32Subtract) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_253);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32SubtractWithOverflow, HashKeyInt32SubtractWithOverflow>: new(p1: in_place_t, f: *mut HashKeyInt32SubtractWithOverflow) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_254);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32ToBoolean, HashKeyInt32ToBoolean>: new(p1: in_place_t, f: *mut HashKeyInt32ToBoolean) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_255);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32ToNumber, HashKeyInt32ToNumber>: new(p1: in_place_t, f: *mut HashKeyInt32ToNumber) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_256);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32ToString, HashKeyInt32ToString>: new(p1: in_place_t, f: *mut HashKeyInt32ToString) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_257);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyInt32ToUint8Clamped, HashKeyInt32ToUint8Clamped>: new(p1: in_place_t, f: *mut HashKeyInt32ToUint8Clamped) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_258);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyIntPtrConstant, HashKeyIntPtrConstant>: new(p1: in_place_t, f: *mut HashKeyIntPtrConstant) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_259);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyIntPtrToBoolean, HashKeyIntPtrToBoolean>: new(p1: in_place_t, f: *mut HashKeyIntPtrToBoolean) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_260);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyIntPtrToNumber, HashKeyIntPtrToNumber>: new(p1: in_place_t, f: *mut HashKeyIntPtrToNumber) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_261);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyJump, HashKeyJump>: new(p1: in_place_t, f: *mut HashKeyJump) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_262);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyJumpLoop, HashKeyJumpLoop>: new(p1: in_place_t, f: *mut HashKeyJumpLoop) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_263);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadContextSlot, HashKeyLoadContextSlot>: new(p1: in_place_t, f: *mut HashKeyLoadContextSlot) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_264);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadContextSlotNoCells, HashKeyLoadContextSlotNoCells>: new(p1: in_place_t, f: *mut HashKeyLoadContextSlotNoCells) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_265);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadDataViewByteLength, HashKeyLoadDataViewByteLength>: new(p1: in_place_t, f: *mut HashKeyLoadDataViewByteLength) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_266);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadDataViewDataPointer, HashKeyLoadDataViewDataPointer>: new(p1: in_place_t, f: *mut HashKeyLoadDataViewDataPointer) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_267);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadDictionaryField, HashKeyLoadDictionaryField>: new(p1: in_place_t, f: *mut HashKeyLoadDictionaryField) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_268);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadDoubleConstantTypedArrayElement, HashKeyLoadDoubleConstantTypedArrayElement>: new(p1: in_place_t, f: *mut HashKeyLoadDoubleConstantTypedArrayElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_269);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadDoubleDataViewElement, HashKeyLoadDoubleDataViewElement>: new(p1: in_place_t, f: *mut HashKeyLoadDoubleDataViewElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_270);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadDoubleTypedArrayElement, HashKeyLoadDoubleTypedArrayElement>: new(p1: in_place_t, f: *mut HashKeyLoadDoubleTypedArrayElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_271);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadEnumCacheLength, HashKeyLoadEnumCacheLength>: new(p1: in_place_t, f: *mut HashKeyLoadEnumCacheLength) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_272);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadFixedArrayElement, HashKeyLoadFixedArrayElement>: new(p1: in_place_t, f: *mut HashKeyLoadFixedArrayElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_273);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadFixedDoubleArrayElement, HashKeyLoadFixedDoubleArrayElement>: new(p1: in_place_t, f: *mut HashKeyLoadFixedDoubleArrayElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_274);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadFloat64, HashKeyLoadFloat64>: new(p1: in_place_t, f: *mut HashKeyLoadFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_275);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadGlobal, HashKeyLoadGlobal>: new(p1: in_place_t, f: *mut HashKeyLoadGlobal) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_276);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadHoleyFixedDoubleArrayElement, HashKeyLoadHoleyFixedDoubleArrayElement>: new(p1: in_place_t, f: *mut HashKeyLoadHoleyFixedDoubleArrayElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_277);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadInt32, HashKeyLoadInt32>: new(p1: in_place_t, f: *mut HashKeyLoadInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_278);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadInt32DataViewElement, HashKeyLoadInt32DataViewElement>: new(p1: in_place_t, f: *mut HashKeyLoadInt32DataViewElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_279);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadNamedFromSuperGeneric, HashKeyLoadNamedFromSuperGeneric>: new(p1: in_place_t, f: *mut HashKeyLoadNamedFromSuperGeneric) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_280);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadNamedGeneric, HashKeyLoadNamedGeneric>: new(p1: in_place_t, f: *mut HashKeyLoadNamedGeneric) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_281);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadSignedIntConstantTypedArrayElement, HashKeyLoadSignedIntConstantTypedArrayElement>: new(p1: in_place_t, f: *mut HashKeyLoadSignedIntConstantTypedArrayElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_282);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadSignedIntTypedArrayElement, HashKeyLoadSignedIntTypedArrayElement>: new(p1: in_place_t, f: *mut HashKeyLoadSignedIntTypedArrayElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_283);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadTaggedField_2, HashKeyLoadTaggedField_2>: new(p1: in_place_t, f: *mut HashKeyLoadTaggedField_2) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_284);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadTaggedFieldByFieldIndex, HashKeyLoadTaggedFieldByFieldIndex>: new(p1: in_place_t, f: *mut HashKeyLoadTaggedFieldByFieldIndex) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_285);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadTypedArrayLength, HashKeyLoadTypedArrayLength>: new(p1: in_place_t, f: *mut HashKeyLoadTypedArrayLength) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_286);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadUint32DataViewElement, HashKeyLoadUint32DataViewElement>: new(p1: in_place_t, f: *mut HashKeyLoadUint32DataViewElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_287);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadUnsignedIntConstantTypedArrayElement, HashKeyLoadUnsignedIntConstantTypedArrayElement>: new(p1: in_place_t, f: *mut HashKeyLoadUnsignedIntConstantTypedArrayElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_288);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLoadUnsignedIntTypedArrayElement, HashKeyLoadUnsignedIntTypedArrayElement>: new(p1: in_place_t, f: *mut HashKeyLoadUnsignedIntTypedArrayElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_289);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyLogicalNot, HashKeyLogicalNot>: new(p1: in_place_t, f: *mut HashKeyLogicalNot) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_290);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyMajorGCForCompilerTesting, HashKeyMajorGCForCompilerTesting>: new(p1: in_place_t, f: *mut HashKeyMajorGCForCompilerTesting) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_291);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyMapPrototypeGet, HashKeyMapPrototypeGet>: new(p1: in_place_t, f: *mut HashKeyMapPrototypeGet) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_292);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyMapPrototypeGetInt32Key, HashKeyMapPrototypeGetInt32Key>: new(p1: in_place_t, f: *mut HashKeyMapPrototypeGetInt32Key) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_293);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyMaybeGrowFastElements, HashKeyMaybeGrowFastElements>: new(p1: in_place_t, f: *mut HashKeyMaybeGrowFastElements) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_294);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyMigrateMapIfNeeded, HashKeyMigrateMapIfNeeded>: new(p1: in_place_t, f: *mut HashKeyMigrateMapIfNeeded) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_295);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyNewConsString, HashKeyNewConsString>: new(p1: in_place_t, f: *mut HashKeyNewConsString) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_296);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyNumberToString, HashKeyNumberToString>: new(p1: in_place_t, f: *mut HashKeyNumberToString) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_297);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyObjectIsArray, HashKeyObjectIsArray>: new(p1: in_place_t, f: *mut HashKeyObjectIsArray) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_298);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyProcessWasmArgument, HashKeyProcessWasmArgument>: new(p1: in_place_t, f: *mut HashKeyProcessWasmArgument) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_299);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyReduceInterruptBudgetForLoop, HashKeyReduceInterruptBudgetForLoop>: new(p1: in_place_t, f: *mut HashKeyReduceInterruptBudgetForLoop) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_300);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyReduceInterruptBudgetForReturn, HashKeyReduceInterruptBudgetForReturn>: new(p1: in_place_t, f: *mut HashKeyReduceInterruptBudgetForReturn) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_301);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyRegisterInput, HashKeyRegisterInput>: new(p1: in_place_t, f: *mut HashKeyRegisterInput) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_302);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyRestLength, HashKeyRestLength>: new(p1: in_place_t, f: *mut HashKeyRestLength) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_303);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyRetain, HashKeyRetain>: new(p1: in_place_t, f: *mut HashKeyRetain) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_304);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyReturn, HashKeyReturn>: new(p1: in_place_t, f: *mut HashKeyReturn) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_305);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyReturnedValue, HashKeyReturnedValue>: new(p1: in_place_t, f: *mut HashKeyReturnedValue) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_306);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyRootConstant, HashKeyRootConstant>: new(p1: in_place_t, f: *mut HashKeyRootConstant) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_307);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeySetContinuationPreservedEmbedderData, HashKeySetContinuationPreservedEmbedderData>: new(p1: in_place_t, f: *mut HashKeySetContinuationPreservedEmbedderData) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_308);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeySetKeyedGeneric, HashKeySetKeyedGeneric>: new(p1: in_place_t, f: *mut HashKeySetKeyedGeneric) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_309);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeySetNamedGeneric, HashKeySetNamedGeneric>: new(p1: in_place_t, f: *mut HashKeySetNamedGeneric) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_310);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeySetPendingMessage, HashKeySetPendingMessage>: new(p1: in_place_t, f: *mut HashKeySetPendingMessage) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_311);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeySetPrototypeHas, HashKeySetPrototypeHas>: new(p1: in_place_t, f: *mut HashKeySetPrototypeHas) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_312);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeySmiConstant, HashKeySmiConstant>: new(p1: in_place_t, f: *mut HashKeySmiConstant) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_313);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeySmiToString, HashKeySmiToString>: new(p1: in_place_t, f: *mut HashKeySmiToString) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_314);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreContextSlotWithWriteBarrier, HashKeyStoreContextSlotWithWriteBarrier>: new(p1: in_place_t, f: *mut HashKeyStoreContextSlotWithWriteBarrier) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_315);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreDoubleConstantTypedArrayElement, HashKeyStoreDoubleConstantTypedArrayElement>: new(p1: in_place_t, f: *mut HashKeyStoreDoubleConstantTypedArrayElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_316);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreDoubleDataViewElement, HashKeyStoreDoubleDataViewElement>: new(p1: in_place_t, f: *mut HashKeyStoreDoubleDataViewElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_317);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreDoubleTypedArrayElement, HashKeyStoreDoubleTypedArrayElement>: new(p1: in_place_t, f: *mut HashKeyStoreDoubleTypedArrayElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_318);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreFixedArrayElementNoWriteBarrier, HashKeyStoreFixedArrayElementNoWriteBarrier>: new(p1: in_place_t, f: *mut HashKeyStoreFixedArrayElementNoWriteBarrier) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_319);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreFixedArrayElementWithWriteBarrier, HashKeyStoreFixedArrayElementWithWriteBarrier>: new(p1: in_place_t, f: *mut HashKeyStoreFixedArrayElementWithWriteBarrier) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_320);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreFixedDoubleArrayElement, HashKeyStoreFixedDoubleArrayElement>: new(p1: in_place_t, f: *mut HashKeyStoreFixedDoubleArrayElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_321);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreFixedDoubleArrayHole, HashKeyStoreFixedDoubleArrayHole>: new(p1: in_place_t, f: *mut HashKeyStoreFixedDoubleArrayHole) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_322);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreFixedHoleyDoubleArrayElement, HashKeyStoreFixedHoleyDoubleArrayElement>: new(p1: in_place_t, f: *mut HashKeyStoreFixedHoleyDoubleArrayElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_323);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreFloat64, HashKeyStoreFloat64>: new(p1: in_place_t, f: *mut HashKeyStoreFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_324);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreFloat64ContextCell, HashKeyStoreFloat64ContextCell>: new(p1: in_place_t, f: *mut HashKeyStoreFloat64ContextCell) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_325);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreGlobal, HashKeyStoreGlobal>: new(p1: in_place_t, f: *mut HashKeyStoreGlobal) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_326);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreInArrayLiteralGeneric, HashKeyStoreInArrayLiteralGeneric>: new(p1: in_place_t, f: *mut HashKeyStoreInArrayLiteralGeneric) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_327);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreInt32, HashKeyStoreInt32>: new(p1: in_place_t, f: *mut HashKeyStoreInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_328);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreInt32ContextCell, HashKeyStoreInt32ContextCell>: new(p1: in_place_t, f: *mut HashKeyStoreInt32ContextCell) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_329);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreInt32DataViewElement, HashKeyStoreInt32DataViewElement>: new(p1: in_place_t, f: *mut HashKeyStoreInt32DataViewElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_330);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreIntConstantTypedArrayElement, HashKeyStoreIntConstantTypedArrayElement>: new(p1: in_place_t, f: *mut HashKeyStoreIntConstantTypedArrayElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_331);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreIntTypedArrayElement, HashKeyStoreIntTypedArrayElement>: new(p1: in_place_t, f: *mut HashKeyStoreIntTypedArrayElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_332);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreMap, HashKeyStoreMap>: new(p1: in_place_t, f: *mut HashKeyStoreMap) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_333);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreSmiContextCell, HashKeyStoreSmiContextCell>: new(p1: in_place_t, f: *mut HashKeyStoreSmiContextCell) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_334);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreTaggedFieldNoWriteBarrier, HashKeyStoreTaggedFieldNoWriteBarrier>: new(p1: in_place_t, f: *mut HashKeyStoreTaggedFieldNoWriteBarrier) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_335);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreTaggedFieldWithWriteBarrier, HashKeyStoreTaggedFieldWithWriteBarrier>: new(p1: in_place_t, f: *mut HashKeyStoreTaggedFieldWithWriteBarrier) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_336);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStoreTrustedPointerFieldWithWriteBarrier, HashKeyStoreTrustedPointerFieldWithWriteBarrier>: new(p1: in_place_t, f: *mut HashKeyStoreTrustedPointerFieldWithWriteBarrier) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_337);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStringAt, HashKeyStringAt>: new(p1: in_place_t, f: *mut HashKeyStringAt) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_338);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStringConcat, HashKeyStringConcat>: new(p1: in_place_t, f: *mut HashKeyStringConcat) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_339);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStringEqual, HashKeyStringEqual>: new(p1: in_place_t, f: *mut HashKeyStringEqual) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_340);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStringIndexOf, HashKeyStringIndexOf>: new(p1: in_place_t, f: *mut HashKeyStringIndexOf) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_341);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStringLength, HashKeyStringLength>: new(p1: in_place_t, f: *mut HashKeyStringLength) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_342);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStringLocaleCompareIntl, HashKeyStringLocaleCompareIntl>: new(p1: in_place_t, f: *mut HashKeyStringLocaleCompareIntl) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_343);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStringSlice, HashKeyStringSlice>: new(p1: in_place_t, f: *mut HashKeyStringSlice) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_344);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStringSubstring, HashKeyStringSubstring>: new(p1: in_place_t, f: *mut HashKeyStringSubstring) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_345);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeySwitch, HashKeySwitch>: new(p1: in_place_t, f: *mut HashKeySwitch) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_346);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTaggedCountLeadingZeros, HashKeyTaggedCountLeadingZeros>: new(p1: in_place_t, f: *mut HashKeyTaggedCountLeadingZeros) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_347);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTaggedEqual, HashKeyTaggedEqual>: new(p1: in_place_t, f: *mut HashKeyTaggedEqual) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_348);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTaggedIndexConstant, HashKeyTaggedIndexConstant>: new(p1: in_place_t, f: *mut HashKeyTaggedIndexConstant) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_349);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTaggedNotEqual, HashKeyTaggedNotEqual>: new(p1: in_place_t, f: *mut HashKeyTaggedNotEqual) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_350);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTestInstanceOf, HashKeyTestInstanceOf>: new(p1: in_place_t, f: *mut HashKeyTestInstanceOf) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_351);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTestTypeOf, HashKeyTestTypeOf>: new(p1: in_place_t, f: *mut HashKeyTestTypeOf) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_352);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTestUndetectable, HashKeyTestUndetectable>: new(p1: in_place_t, f: *mut HashKeyTestUndetectable) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_353);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyThrow, HashKeyThrow>: new(p1: in_place_t, f: *mut HashKeyThrow) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_354);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyThrowIfNotCallable, HashKeyThrowIfNotCallable>: new(p1: in_place_t, f: *mut HashKeyThrowIfNotCallable) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_355);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyThrowIfNotSuperConstructor, HashKeyThrowIfNotSuperConstructor>: new(p1: in_place_t, f: *mut HashKeyThrowIfNotSuperConstructor) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_356);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyThrowReferenceErrorIfTdzHole, HashKeyThrowReferenceErrorIfTdzHole>: new(p1: in_place_t, f: *mut HashKeyThrowReferenceErrorIfTdzHole) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_357);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyThrowSuperAlreadyCalledIfNotTdzHole, HashKeyThrowSuperAlreadyCalledIfNotTdzHole>: new(p1: in_place_t, f: *mut HashKeyThrowSuperAlreadyCalledIfNotTdzHole) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_358);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyThrowSuperNotCalledIfTdzHole, HashKeyThrowSuperNotCalledIfTdzHole>: new(p1: in_place_t, f: *mut HashKeyThrowSuperNotCalledIfTdzHole) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_359);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyToBoolean, HashKeyToBoolean>: new(p1: in_place_t, f: *mut HashKeyToBoolean) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_360);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyToBooleanLogicalNot, HashKeyToBooleanLogicalNot>: new(p1: in_place_t, f: *mut HashKeyToBooleanLogicalNot) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_361);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyToName, HashKeyToName>: new(p1: in_place_t, f: *mut HashKeyToName) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_362);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyToNumberOrNumeric, HashKeyToNumberOrNumeric>: new(p1: in_place_t, f: *mut HashKeyToNumberOrNumeric) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_363);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyToObject, HashKeyToObject>: new(p1: in_place_t, f: *mut HashKeyToObject) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_364);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyToString, HashKeyToString>: new(p1: in_place_t, f: *mut HashKeyToString) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_365);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTransitionAndStoreArrayElement, HashKeyTransitionAndStoreArrayElement>: new(p1: in_place_t, f: *mut HashKeyTransitionAndStoreArrayElement) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_366);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTransitionElementsKind, HashKeyTransitionElementsKind>: new(p1: in_place_t, f: *mut HashKeyTransitionElementsKind) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_367);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTransitionElementsKindOrCheckMap, HashKeyTransitionElementsKindOrCheckMap>: new(p1: in_place_t, f: *mut HashKeyTransitionElementsKindOrCheckMap) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_368);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTrap, HashKeyTrap>: new(p1: in_place_t, f: *mut HashKeyTrap) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_369);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTruncateCheckedNumberAsSafeIntToInt32, HashKeyTruncateCheckedNumberAsSafeIntToInt32>: new(p1: in_place_t, f: *mut HashKeyTruncateCheckedNumberAsSafeIntToInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_370);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTruncateCheckedNumberOrOddballToInt32, HashKeyTruncateCheckedNumberOrOddballToInt32>: new(p1: in_place_t, f: *mut HashKeyTruncateCheckedNumberOrOddballToInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_371);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTruncateFloat64AsSafeIntToInt32, HashKeyTruncateFloat64AsSafeIntToInt32>: new(p1: in_place_t, f: *mut HashKeyTruncateFloat64AsSafeIntToInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_372);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTruncateFloat64ToInt32, HashKeyTruncateFloat64ToInt32>: new(p1: in_place_t, f: *mut HashKeyTruncateFloat64ToInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_373);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTruncateHoleyFloat64AsSafeIntToInt32, HashKeyTruncateHoleyFloat64AsSafeIntToInt32>: new(p1: in_place_t, f: *mut HashKeyTruncateHoleyFloat64AsSafeIntToInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_374);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTruncateHoleyFloat64ToInt32, HashKeyTruncateHoleyFloat64ToInt32>: new(p1: in_place_t, f: *mut HashKeyTruncateHoleyFloat64ToInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_375);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTruncateUint32ToInt32, HashKeyTruncateUint32ToInt32>: new(p1: in_place_t, f: *mut HashKeyTruncateUint32ToInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_376);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTruncateUnsafeNumberAsSafeIntToInt32, HashKeyTruncateUnsafeNumberAsSafeIntToInt32>: new(p1: in_place_t, f: *mut HashKeyTruncateUnsafeNumberAsSafeIntToInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_377);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTruncateUnsafeNumberOrOddballToInt32, HashKeyTruncateUnsafeNumberOrOddballToInt32>: new(p1: in_place_t, f: *mut HashKeyTruncateUnsafeNumberOrOddballToInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_378);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTrustedConstant, HashKeyTrustedConstant>: new(p1: in_place_t, f: *mut HashKeyTrustedConstant) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_379);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyTurbofanStaticAssert, HashKeyTurbofanStaticAssert>: new(p1: in_place_t, f: *mut HashKeyTurbofanStaticAssert) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_380);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUint32Constant, HashKeyUint32Constant>: new(p1: in_place_t, f: *mut HashKeyUint32Constant) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_381);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUint32ToNumber, HashKeyUint32ToNumber>: new(p1: in_place_t, f: *mut HashKeyUint32ToNumber) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_382);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUint32ToUint8Clamped, HashKeyUint32ToUint8Clamped>: new(p1: in_place_t, f: *mut HashKeyUint32ToUint8Clamped) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_383);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUnsafeFloat64ToHoleyFloat64, HashKeyUnsafeFloat64ToHoleyFloat64>: new(p1: in_place_t, f: *mut HashKeyUnsafeFloat64ToHoleyFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_384);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUnsafeFloat64ToInt32, HashKeyUnsafeFloat64ToInt32>: new(p1: in_place_t, f: *mut HashKeyUnsafeFloat64ToInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_385);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUnsafeHoleyFloat64ToFloat64, HashKeyUnsafeHoleyFloat64ToFloat64>: new(p1: in_place_t, f: *mut HashKeyUnsafeHoleyFloat64ToFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_386);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUnsafeHoleyFloat64ToInt32, HashKeyUnsafeHoleyFloat64ToInt32>: new(p1: in_place_t, f: *mut HashKeyUnsafeHoleyFloat64ToInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_387);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUnsafeInt32ToUint32, HashKeyUnsafeInt32ToUint32>: new(p1: in_place_t, f: *mut HashKeyUnsafeInt32ToUint32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_388);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUnsafeNumberOrOddballToFloat64, HashKeyUnsafeNumberOrOddballToFloat64>: new(p1: in_place_t, f: *mut HashKeyUnsafeNumberOrOddballToFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_389);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUnsafeNumberOrOddballToHoleyFloat64, HashKeyUnsafeNumberOrOddballToHoleyFloat64>: new(p1: in_place_t, f: *mut HashKeyUnsafeNumberOrOddballToHoleyFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_390);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUnsafeNumberToFloat64, HashKeyUnsafeNumberToFloat64>: new(p1: in_place_t, f: *mut HashKeyUnsafeNumberToFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_391);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUnsafeSmiTagFloat64, HashKeyUnsafeSmiTagFloat64>: new(p1: in_place_t, f: *mut HashKeyUnsafeSmiTagFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_392);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUnsafeSmiTagHoleyFloat64, HashKeyUnsafeSmiTagHoleyFloat64>: new(p1: in_place_t, f: *mut HashKeyUnsafeSmiTagHoleyFloat64) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_393);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUnsafeSmiTagInt32, HashKeyUnsafeSmiTagInt32>: new(p1: in_place_t, f: *mut HashKeyUnsafeSmiTagInt32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_394);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUnsafeSmiTagIntPtr, HashKeyUnsafeSmiTagIntPtr>: new(p1: in_place_t, f: *mut HashKeyUnsafeSmiTagIntPtr) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_395);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUnsafeSmiTagUint32, HashKeyUnsafeSmiTagUint32>: new(p1: in_place_t, f: *mut HashKeyUnsafeSmiTagUint32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_396);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUnsafeSmiUntag, HashKeyUnsafeSmiUntag>: new(p1: in_place_t, f: *mut HashKeyUnsafeSmiUntag) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_397);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUnwrapStringWrapper, HashKeyUnwrapStringWrapper>: new(p1: in_place_t, f: *mut HashKeyUnwrapStringWrapper) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_398);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUpdateJSArrayLength, HashKeyUpdateJSArrayLength>: new(p1: in_place_t, f: *mut HashKeyUpdateJSArrayLength) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_399);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyVirtualObject, HashKeyVirtualObject>: new(p1: in_place_t, f: *mut HashKeyVirtualObject) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_400);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyWeakMapPrototypeGet, HashKeyWeakMapPrototypeGet>: new(p1: in_place_t, f: *mut HashKeyWeakMapPrototypeGet) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_401);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyPhi, HashKeyPhi>: new(p1: in_place_t, f: *mut HashKeyPhi) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_402);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyPhi_2, HashKeyPhi_2>: new(p1: in_place_t, f: *mut HashKeyPhi_2) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_403);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyValueNode, HashKeyValueNode>: new(p1: in_place_t, f: *mut HashKeyValueNode) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_404);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyVirtualObject_2, HashKeyVirtualObject_2>: new(p1: in_place_t, f: *mut HashKeyVirtualObject_2) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_hash_eq_hash_405);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKey<StringHash, string_view, true, 0>, HashKey<StringHash, string_view, true, 0>>: new(p1: in_place_t, f: *mut HashKey<StringHash, string_view, true, 0>) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_string_hash);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyFastTypeIdType, HashKeyFastTypeIdType>: new(p1: in_place_t, f: *mut HashKeyFastTypeIdType) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_fast_type_id_type);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStringDictionaryEntry, HashKeyStringDictionaryEntry>: new(p1: in_place_t, f: *mut HashKeyStringDictionaryEntry) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_string_2);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyI32Vector, HashKeyI32Vector>: new(p1: in_place_t, f: *mut HashKeyI32Vector) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_i32_vector);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyU8Vector, HashKeyU8Vector>: new(p1: in_place_t, f: *mut HashKeyU8Vector) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_u8_vector);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyU16Vector, HashKeyU16Vector>: new(p1: in_place_t, f: *mut HashKeyU16Vector) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_u16_vector);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyI32I32, HashKeyI32I32>: new(p1: in_place_t, f: *mut HashKeyI32I32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_i32_hash);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyOpIndexPair, HashKeyOpIndexPair>: new(p1: in_place_t, f: *mut HashKeyOpIndexPair) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_op_index_pair);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyI8, HashKeyI8>: new(p1: in_place_t, f: *mut HashKeyI8) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_u8_hash);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyU8, HashKeyU8>: new(p1: in_place_t, f: *mut HashKeyU8) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_u8_hash_2);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyI32U32, HashKeyI32U32>: new(p1: in_place_t, f: *mut HashKeyI32U32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_u32);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyU32, HashKeyU32>: new(p1: in_place_t, f: *mut HashKeyU32) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_u32_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUsize, HashKeyUsize>: new(p1: in_place_t, f: *mut HashKeyUsize) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_usize_hash);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyU16, HashKeyU16>: new(p1: in_place_t, f: *mut HashKeyU16) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_u16_hash);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeySnapshotScopeId, HashKeySnapshotScopeId>: new(p1: in_place_t, f: *mut HashKeySnapshotScopeId) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_snapshot_scope_id);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyWasmCodePointer, HashKeyWasmCodePointer>: new(p1: in_place_t, f: *mut HashKeyWasmCodePointer) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_wasm_code_pointer);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBlockIndex, HashKeyBlockIndex>: new(p1: in_place_t, f: *mut HashKeyBlockIndex) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_block_index);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyMemoryAddress, HashKeyMemoryAddress>: new(p1: in_place_t, f: *mut HashKeyMemoryAddress) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_memory_address);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyOpIndex, HashKeyOpIndex>: new(p1: in_place_t, f: *mut HashKeyOpIndex) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_op_index_hash);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStringV, HashKeyStringV>: new(p1: in_place_t, f: *mut HashKeyStringV) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_string);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyNone, HashKeyNone>: new(p1: in_place_t, f: *mut HashKeyNone) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_none);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyObjectField, HashKeyObjectField>: new(p1: in_place_t, f: *mut HashKeyObjectField) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_object_field);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKey<StateHash, *mut DFAState, false, 8>, HashKey<StateHash, *mut DFAState, false, 8>>: new(p1: in_place_t, f: *mut HashKey<StateHash, *mut DFAState, false, 8>) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_state_hash);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKey<PrefilterHash, *mut Prefilter, false, 8>, HashKey<PrefilterHash, *mut Prefilter, false, 8>>: new(p1: in_place_t, f: *mut HashKey<PrefilterHash, *mut Prefilter, false, 8>) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_prefilter_hash);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyBasePage, HashKeyBasePage>: new(p1: in_place_t, f: *mut HashKeyBasePage) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_base_page);
#[cfg(feature = "torque_base")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyUsizePair, HashKeyUsizePair>: new(p1: in_place_t, f: *mut HashKeyUsizePair) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_usize_pair);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKey<HashMutablePage, *mut MutablePage, false, 8>, HashKey<HashMutablePage, *mut MutablePage, false, 8>>: new(p1: in_place_t, f: *mut HashKey<HashMutablePage, *mut MutablePage, false, 8>) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_mutable_page);
#[cfg(feature = "torque_base")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyItem, HashKeyItem>: new(p1: in_place_t, f: *mut HashKeyItem) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_item);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCppGCManagedBase, HashKeyCppGCManagedBase>: new(p1: in_place_t, f: *mut HashKeyCppGCManagedBase) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_object_hasher);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyCppHeapExternalObject, HashKeyCppHeapExternalObject>: new(p1: in_place_t, f: *mut HashKeyCppHeapExternalObject) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_object_hasher_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyExternalString, HashKeyExternalString>: new(p1: in_place_t, f: *mut HashKeyExternalString) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_object_hasher_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKey<ObjectHasher, TaggedHeapObject, false, 8>, HashKey<ObjectHasher, TaggedHeapObject, false, 8>>: new(p1: in_place_t, f: *mut HashKey<ObjectHasher, TaggedHeapObject, false, 8>) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_object_hasher_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyJSObject, HashKeyJSObject>: new(p1: in_place_t, f: *mut HashKeyJSObject) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_object_hasher_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<*mut HashKeyStringTagged, HashKeyStringTagged>: new(p1: in_place_t, f: *mut HashKeyStringTagged) -> Self = FunctionRef::<unsafe fn(usize, usize) -> usize>::new_in_place_t_object_hasher_6);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<*const MaglevGraphBuilderTryReduceReflectGetClosure, *const MaglevGraphBuilderTryReduceReflectGetClosure>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceReflectGetClosure) -> Self = FunctionRef::<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>::new_in_place_t_try_reduce_reflect_get_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<*const MaglevGraphBuilderTryReduceReflectHasClosure, *const MaglevGraphBuilderTryReduceReflectHasClosure>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceReflectHasClosure) -> Self = FunctionRef::<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>::new_in_place_t_try_reduce_reflect_has_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<*const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_2, *const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_2>: new(p1: in_place_t, f: *const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_2) -> Self = FunctionRef::<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>::new_in_place_t_build_check_internalized_string_value_or_by_reference_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<*const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_3, *const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_3>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_3) -> Self = FunctionRef::<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>::new_in_place_t_try_reduce_function_prototype_apply_call_with_receiver_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<*const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure, *const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure) -> Self = FunctionRef::<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>::new_in_place_t_try_reduce_construct_array_constructor_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<*const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::MappedArguments as u8 }>, *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::MappedArguments as u8 }>>: new(p1: in_place_t, f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::MappedArguments as u8 }>) -> Self = FunctionRef::<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>::new_in_place_t_build_virtual_arguments_object_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<*const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::UnmappedArguments as u8 }>, *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::UnmappedArguments as u8 }>>: new(p1: in_place_t, f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::UnmappedArguments as u8 }>) -> Self = FunctionRef::<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>::new_in_place_t_build_virtual_arguments_object_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<*const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::RestParameter as u8 }>, *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::RestParameter as u8 }>>: new(p1: in_place_t, f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::RestParameter as u8 }>) -> Self = FunctionRef::<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>::new_in_place_t_build_virtual_arguments_object_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<*const MaglevGraphBuilderTryReduceGetIteratorClosure_5, *const MaglevGraphBuilderTryReduceGetIteratorClosure_5>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceGetIteratorClosure_5) -> Self = FunctionRef::<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>::new_in_place_t_try_reduce_get_iterator_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<*const MaglevGraphBuilderTryReduceGetIteratorClosure_6, *const MaglevGraphBuilderTryReduceGetIteratorClosure_6>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceGetIteratorClosure_6) -> Self = FunctionRef::<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>::new_in_place_t_try_reduce_get_iterator_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<*const TryReduceArrayIteratorForOfNextClosure_2, *const TryReduceArrayIteratorForOfNextClosure_2>: new(p1: in_place_t, f: *const TryReduceArrayIteratorForOfNextClosure_2) -> Self = FunctionRef::<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>::new_in_place_t_try_reduce_array_iterator_for_of_next_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<*const BuildForOfNextFallbackClosure_2, *const BuildForOfNextFallbackClosure_2>: new(p1: in_place_t, f: *const BuildForOfNextFallbackClosure_2) -> Self = FunctionRef::<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>::new_in_place_t_build_for_of_next_fallback_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<*const MaglevGraphBuilderTryBuildNewConsStringClosure_4, *const MaglevGraphBuilderTryBuildNewConsStringClosure_4>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildNewConsStringClosure_4) -> Self = FunctionRef::<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>::new_in_place_t_try_build_new_cons_string_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<*const MaglevGraphBuilderTryBuildNewConsStringClosure_6, *const MaglevGraphBuilderTryBuildNewConsStringClosure_6>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildNewConsStringClosure_6) -> Self = FunctionRef::<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>::new_in_place_t_try_build_new_cons_string_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<*const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure, *const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure) -> Self = FunctionRef::<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>::new_in_place_t_try_reduce_type_of_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<*const MaglevGraphBuilderTryBuildElementAccessOnStringClosure_3, *const MaglevGraphBuilderTryBuildElementAccessOnStringClosure_3>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildElementAccessOnStringClosure_3) -> Self = FunctionRef::<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>::new_in_place_t_try_build_element_access_on_string_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<*const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_3, *const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_3>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_3) -> Self = FunctionRef::<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>::new_in_place_t_try_build_element_access_on_typed_array_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<*const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_3, *const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_3>: new(p1: in_place_t, f: *const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_3) -> Self = FunctionRef::<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>::new_in_place_t_build_element_load_on_js_array_or_js_object_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<*const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure, *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure) -> Self = FunctionRef::<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>::new_in_place_t_try_build_proxy_property_access_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef_3 as New<*const MaglevGraphBuilderTryReduceArrayForEachClosure_2, *const MaglevGraphBuilderTryReduceArrayForEachClosure_2>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceArrayForEachClosure_2) -> Self = Self::new_in_place_t_try_reduce_array_for_each_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef_3 as New<*const MaglevGraphBuilderTryReduceArrayMapClosure_4, *const MaglevGraphBuilderTryReduceArrayMapClosure_4>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceArrayMapClosure_4) -> Self = Self::new_in_place_t_try_reduce_array_map_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef_4 as New<*const MaglevGraphBuilderTryReduceArrayForEachClosure, *const MaglevGraphBuilderTryReduceArrayForEachClosure>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceArrayForEachClosure) -> Self = Self::new_in_place_t_try_reduce_array_for_each_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef_4 as New<*const MaglevGraphBuilderTryReduceArrayMapClosure_3, *const MaglevGraphBuilderTryReduceArrayMapClosure_3>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceArrayMapClosure_3) -> Self = Self::new_in_place_t_try_reduce_array_map_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryReduceReflectGetClosure_2, *const MaglevGraphBuilderTryReduceReflectGetClosure_2>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceReflectGetClosure_2) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_reflect_get_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryReduceReflectGetClosure_3, *const MaglevGraphBuilderTryReduceReflectGetClosure_3>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceReflectGetClosure_3) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_reflect_get_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryReduceReflectHasClosure_2, *const MaglevGraphBuilderTryReduceReflectHasClosure_2>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceReflectHasClosure_2) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_reflect_has_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryReduceReflectHasClosure_3, *const MaglevGraphBuilderTryReduceReflectHasClosure_3>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceReflectHasClosure_3) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_reflect_has_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure, *const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure>: new(p1: in_place_t, f: *const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_check_internalized_string_value_or_by_reference_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_3, *const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_3>: new(p1: in_place_t, f: *const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_3) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_check_internalized_string_value_or_by_reference_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure, *const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_function_prototype_apply_call_with_receiver_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_2, *const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_2>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_2) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_function_prototype_apply_call_with_receiver_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_2, *const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_2>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_2) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_construct_array_constructor_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_3, *const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_3>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_3) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_construct_array_constructor_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::UnmappedArguments as u8 }>, *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::UnmappedArguments as u8 }>>: new(p1: in_place_t, f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::UnmappedArguments as u8 }>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_virtual_arguments_object_closure_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::RestParameter as u8 }>, *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::RestParameter as u8 }>>: new(p1: in_place_t, f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::RestParameter as u8 }>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_virtual_arguments_object_closure_6);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::MappedArguments as u8 }>, *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::MappedArguments as u8 }>>: new(p1: in_place_t, f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::MappedArguments as u8 }>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_virtual_arguments_object_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::MappedArguments as u8 }>, *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::MappedArguments as u8 }>>: new(p1: in_place_t, f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::MappedArguments as u8 }>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_virtual_arguments_object_closure_7);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::RestParameter as u8 }>, *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::RestParameter as u8 }>>: new(p1: in_place_t, f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::RestParameter as u8 }>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_virtual_arguments_object_closure_9);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::UnmappedArguments as u8 }>, *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::UnmappedArguments as u8 }>>: new(p1: in_place_t, f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::UnmappedArguments as u8 }>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_virtual_arguments_object_closure_8);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryReduceGetIteratorClosure_3, *const MaglevGraphBuilderTryReduceGetIteratorClosure_3>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceGetIteratorClosure_3) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_get_iterator_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryReduceGetIteratorClosure, *const MaglevGraphBuilderTryReduceGetIteratorClosure>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceGetIteratorClosure) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_get_iterator_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryReduceGetIteratorClosure_4, *const MaglevGraphBuilderTryReduceGetIteratorClosure_4>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceGetIteratorClosure_4) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_get_iterator_closure_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryReduceGetIteratorClosure_2, *const MaglevGraphBuilderTryReduceGetIteratorClosure_2>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceGetIteratorClosure_2) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_get_iterator_closure_6);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const TryReduceArrayIteratorForOfNextClosure_3, *const TryReduceArrayIteratorForOfNextClosure_3>: new(p1: in_place_t, f: *const TryReduceArrayIteratorForOfNextClosure_3) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_iterator_for_of_next_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const TryReduceArrayIteratorForOfNextClosure, *const TryReduceArrayIteratorForOfNextClosure>: new(p1: in_place_t, f: *const TryReduceArrayIteratorForOfNextClosure) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_iterator_for_of_next_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const BuildForOfNextFallbackClosure, *const BuildForOfNextFallbackClosure>: new(p1: in_place_t, f: *const BuildForOfNextFallbackClosure) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_for_of_next_fallback_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const BuildForOfNextFallbackClosure_3, *const BuildForOfNextFallbackClosure_3>: new(p1: in_place_t, f: *const BuildForOfNextFallbackClosure_3) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_for_of_next_fallback_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryBuildNewConsStringClosure, *const MaglevGraphBuilderTryBuildNewConsStringClosure>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildNewConsStringClosure) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_new_cons_string_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryBuildNewConsStringClosure_5, *const MaglevGraphBuilderTryBuildNewConsStringClosure_5>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildNewConsStringClosure_5) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_new_cons_string_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryBuildNewConsStringClosure_2, *const MaglevGraphBuilderTryBuildNewConsStringClosure_2>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildNewConsStringClosure_2) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_new_cons_string_closure_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryBuildNewConsStringClosure_3, *const MaglevGraphBuilderTryBuildNewConsStringClosure_3>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildNewConsStringClosure_3) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_new_cons_string_closure_6);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2, *const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_type_of_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3, *const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_type_of_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const TryBuildNamedAccessClosure, *const TryBuildNamedAccessClosure>: new(p1: in_place_t, f: *const TryBuildNamedAccessClosure) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_named_access_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryBuildElementAccessOnStringClosure_2, *const MaglevGraphBuilderTryBuildElementAccessOnStringClosure_2>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildElementAccessOnStringClosure_2) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_element_access_on_string_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryBuildElementAccessOnStringClosure, *const MaglevGraphBuilderTryBuildElementAccessOnStringClosure>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildElementAccessOnStringClosure) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_element_access_on_string_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_2, *const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_2>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_2) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_element_access_on_typed_array_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure, *const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_element_access_on_typed_array_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_2, *const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_2>: new(p1: in_place_t, f: *const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_2) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_element_load_on_js_array_or_js_object_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure, *const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure>: new(p1: in_place_t, f: *const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_element_load_on_js_array_or_js_object_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2, *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_proxy_property_access_closure_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3, *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_proxy_property_access_closure_7);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const VisitSetPrivateFieldClosure, *const VisitSetPrivateFieldClosure>: new(p1: in_place_t, f: *const VisitSetPrivateFieldClosure) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_visit_set_private_field_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const VisitSetKeyedPropertyClosure, *const VisitSetKeyedPropertyClosure>: new(p1: in_place_t, f: *const VisitSetKeyedPropertyClosure) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_visit_set_keyed_property_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const VisitDefineKeyedOwnPropertyClosure, *const VisitDefineKeyedOwnPropertyClosure>: new(p1: in_place_t, f: *const VisitDefineKeyedOwnPropertyClosure) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_visit_define_keyed_own_property_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const TryWithArrayIterationArgsClosure<MaglevGraphBuilder>, *const TryWithArrayIterationArgsClosure<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const TryWithArrayIterationArgsClosure<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_with_array_iteration_args_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const TryWithArrayIterationArgsClosure_2<MaglevGraphOptimizer>, *const TryWithArrayIterationArgsClosure_2<MaglevGraphOptimizer>>: new(p1: in_place_t, f: *const TryWithArrayIterationArgsClosure_2<MaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_with_array_iteration_args_closure_8);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const TryWithArrayIterationArgsClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const TryWithArrayIterationArgsClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const TryWithArrayIterationArgsClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_with_array_iteration_args_closure_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const TryWithArrayIterationArgsClosure_2<MaglevGraphBuilder>, *const TryWithArrayIterationArgsClosure_2<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const TryWithArrayIterationArgsClosure_2<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_with_array_iteration_args_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphBuilder>, *const MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphOptimizer>, *const MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphBuilder>, *const MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphBuilder>, *const MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_6);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_8);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphBuilder>, *const MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_7);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_10);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphBuilder>, *const MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_9);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_12);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphBuilder>, *const MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_11);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildInt32MaxClosure<MaglevGraphBuilder>, *const MaglevReducerBuildInt32MaxClosure<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerBuildInt32MaxClosure<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_max_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildInt32MaxClosure<MaglevGraphOptimizer>, *const MaglevReducerBuildInt32MaxClosure<MaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerBuildInt32MaxClosure<MaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_max_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildInt32MaxClosure_2<MaglevGraphBuilder>, *const MaglevReducerBuildInt32MaxClosure_2<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerBuildInt32MaxClosure_2<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_max_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildInt32MaxClosure_2<MaglevGraphOptimizer>, *const MaglevReducerBuildInt32MaxClosure_2<MaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerBuildInt32MaxClosure_2<MaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_max_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildInt32MinClosure<MaglevGraphOptimizer>, *const MaglevReducerBuildInt32MinClosure<MaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerBuildInt32MinClosure<MaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_min_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildInt32MinClosure<MaglevGraphBuilder>, *const MaglevReducerBuildInt32MinClosure<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerBuildInt32MinClosure<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_min_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildInt32MinClosure_2<MaglevGraphBuilder>, *const MaglevReducerBuildInt32MinClosure_2<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerBuildInt32MinClosure_2<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_min_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildInt32MinClosure_2<MaglevGraphOptimizer>, *const MaglevReducerBuildInt32MinClosure_2<MaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerBuildInt32MinClosure_2<MaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_min_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildInt32SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const MaglevReducerBuildInt32SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerBuildInt32SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_sign_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildInt32SignClosure_3<MaglevGraphBuilder>, *const MaglevReducerBuildInt32SignClosure_3<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerBuildInt32SignClosure_3<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_sign_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildInt32SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const MaglevReducerBuildInt32SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerBuildInt32SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_sign_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildInt32SignClosure_4<MaglevGraphBuilder>, *const MaglevReducerBuildInt32SignClosure_4<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerBuildInt32SignClosure_4<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_sign_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildInt32SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const MaglevReducerBuildInt32SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerBuildInt32SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_sign_closure_6);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildInt32SignClosure<MaglevGraphBuilder>, *const MaglevReducerBuildInt32SignClosure<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerBuildInt32SignClosure<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_sign_closure_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildInt32SignClosure_2<MaglevGraphBuilder>, *const MaglevReducerBuildInt32SignClosure_2<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerBuildInt32SignClosure_2<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_sign_closure_7);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildInt32SignClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const MaglevReducerBuildInt32SignClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerBuildInt32SignClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_sign_closure_8);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildFloat64SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const MaglevReducerBuildFloat64SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerBuildFloat64SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_float64_sign_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildFloat64SignClosure_3<MaglevGraphBuilder>, *const MaglevReducerBuildFloat64SignClosure_3<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerBuildFloat64SignClosure_3<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_float64_sign_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildFloat64SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const MaglevReducerBuildFloat64SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerBuildFloat64SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_float64_sign_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildFloat64SignClosure_4<MaglevGraphBuilder>, *const MaglevReducerBuildFloat64SignClosure_4<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerBuildFloat64SignClosure_4<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_float64_sign_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildFloat64SignClosure<MaglevGraphBuilder>, *const MaglevReducerBuildFloat64SignClosure<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerBuildFloat64SignClosure<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_float64_sign_closure_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildFloat64SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const MaglevReducerBuildFloat64SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerBuildFloat64SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_float64_sign_closure_6);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildFloat64SignClosure_2<MaglevGraphOptimizer>, *const MaglevReducerBuildFloat64SignClosure_2<MaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerBuildFloat64SignClosure_2<MaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_float64_sign_closure_8);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerBuildFloat64SignClosure_2<MaglevGraphBuilder>, *const MaglevReducerBuildFloat64SignClosure_2<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerBuildFloat64SignClosure_2<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_float64_sign_closure_7);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphBuilder>, *const MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_char_at_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_char_at_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_char_at_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphBuilder>, *const MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_char_at_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_char_code_at_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<MaglevGraphBuilder>, *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_char_code_at_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<MaglevGraphBuilder>, *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_char_code_at_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_char_code_at_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceStringPrototypeCodePointAtClosure<MaglevGraphBuilder>, *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_code_point_at_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceStringPrototypeCodePointAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_code_point_at_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<MaglevGraphBuilder>, *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_code_point_at_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_code_point_at_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_slice_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphBuilder>, *const MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_slice_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphBuilder>, *const MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphBuilder>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphBuilder>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_slice_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, *const MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>: new(p1: in_place_t, f: *const MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_slice_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderClosure, *const MaglevGraphBuilderClosure>: new(p1: in_place_t, f: *const MaglevGraphBuilderClosure) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_maglev_graph_builder_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<*const MaglevGraphBuilderClosure_2, *const MaglevGraphBuilderClosure_2>: new(p1: in_place_t, f: *const MaglevGraphBuilderClosure_2) -> Self = FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_maglev_graph_builder_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, i32) -> ReduceResult> as New<*const MaglevGraphBuilderBuildCallKnownJSFunctionClosure, *const MaglevGraphBuilderBuildCallKnownJSFunctionClosure>: new(p1: in_place_t, f: *const MaglevGraphBuilderBuildCallKnownJSFunctionClosure) -> Self = FunctionRef::<unsafe fn(usize, i32) -> ReduceResult>::new_in_place_t_build_call_known_js_function_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, i32) -> ReduceResult> as New<*const MaglevGraphBuilderBuildCallKnownJSFunctionClosure_2, *const MaglevGraphBuilderBuildCallKnownJSFunctionClosure_2>: new(p1: in_place_t, f: *const MaglevGraphBuilderBuildCallKnownJSFunctionClosure_2) -> Self = FunctionRef::<unsafe fn(usize, i32) -> ReduceResult>::new_in_place_t_build_call_known_js_function_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, i32) -> ReduceResult> as New<*const VisitCallClosure, *const VisitCallClosure>: new(p1: in_place_t, f: *const VisitCallClosure) -> Self = FunctionRef::<unsafe fn(usize, i32) -> ReduceResult>::new_in_place_t_visit_call_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut ValueNode) -> ReduceResult> as New<*const MaglevGraphBuilderTryReduceArrayMapClosure, *const MaglevGraphBuilderTryReduceArrayMapClosure>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceArrayMapClosure) -> Self = FunctionRef::<unsafe fn(usize, *mut ValueNode) -> ReduceResult>::new_in_place_t_try_reduce_array_map_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult> as New<*const MaglevGraphBuilderTryReduceArrayMapClosure_2, *const MaglevGraphBuilderTryReduceArrayMapClosure_2>: new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceArrayMapClosure_2) -> Self = FunctionRef::<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult>::new_in_place_t_try_reduce_array_map_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult> as New<*const TryReduceCollectionIteratorPrototypeNextClosure, *const TryReduceCollectionIteratorPrototypeNextClosure>: new(p1: in_place_t, f: *const TryReduceCollectionIteratorPrototypeNextClosure) -> Self = FunctionRef::<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult>::new_in_place_t_try_reduce_collection_iterator_prototype_next_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut IteratePointersForTestingClosure, IteratePointersForTestingClosure>: new(p1: in_place_t, f: *mut IteratePointersForTestingClosure) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_iterate_pointers_for_testing_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut FinalizeGarbageCollectionClosure, FinalizeGarbageCollectionClosure>: new(p1: in_place_t, f: *mut FinalizeGarbageCollectionClosure) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_finalize_garbage_collection_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut VisitLocalRootsClosure, VisitLocalRootsClosure>: new(p1: in_place_t, f: *mut VisitLocalRootsClosure) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_visit_local_roots_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut CollectGarbageForTestingClosure, CollectGarbageForTestingClosure>: new(p1: in_place_t, f: *mut CollectGarbageForTestingClosure) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_collect_garbage_for_testing_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut HeapCollectGarbageClosure, HeapCollectGarbageClosure>: new(p1: in_place_t, f: *mut HeapCollectGarbageClosure) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_collect_garbage_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut MarkReachableObjectsClosure, MarkReachableObjectsClosure>: new(p1: in_place_t, f: *mut MarkReachableObjectsClosure) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_mark_reachable_objects_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteBackgroundThreadWhileParkedClosure<ParseOnBackgroundClosure>, ExecuteBackgroundThreadWhileParkedClosure<ParseOnBackgroundClosure>>: new(p1: in_place_t, f: *mut ExecuteBackgroundThreadWhileParkedClosure<ParseOnBackgroundClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_background_thread_while_parked_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteBackgroundThreadWhileParkedClosure<ExecuteJobImplClosure>, ExecuteBackgroundThreadWhileParkedClosure<ExecuteJobImplClosure>>: new(p1: in_place_t, f: *mut ExecuteBackgroundThreadWhileParkedClosure<ExecuteJobImplClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_background_thread_while_parked_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteWhileParkedClosure<PersistentHandlesThreadRunClosure>, ExecuteWhileParkedClosure<PersistentHandlesThreadRunClosure>>: new(p1: in_place_t, f: *mut ExecuteWhileParkedClosure<PersistentHandlesThreadRunClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_while_parked_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorTrustedToSharedTrustedPointerOnClient>>, ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorTrustedToSharedTrustedPointerOnClient>>>: new(p1: in_place_t, f: *mut ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorTrustedToSharedTrustedPointerOnClient>>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_while_parked_closure_17);
#[cfg(feature = "cctest")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteWhileParkedClosure<StartThreadForTaskAndJoinClosure>, ExecuteWhileParkedClosure<StartThreadForTaskAndJoinClosure>>: new(p1: in_place_t, f: *mut ExecuteWhileParkedClosure<StartThreadForTaskAndJoinClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_while_parked_closure_14);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorIdentityMapOnClientThread>>, ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorIdentityMapOnClientThread>>>: new(p1: in_place_t, f: *mut ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorIdentityMapOnClientThread>>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_while_parked_closure_16);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteWhileParkedClosure<LockMutexClosure>, ExecuteWhileParkedClosure<LockMutexClosure>>: new(p1: in_place_t, f: *mut ExecuteWhileParkedClosure<LockMutexClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_while_parked_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteWhileParkedClosure<ParkedJoinClosure>, ExecuteWhileParkedClosure<ParkedJoinClosure>>: new(p1: in_place_t, f: *mut ExecuteWhileParkedClosure<ParkedJoinClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_while_parked_closure_7);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorInfiniteLooperThread>>, ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorInfiniteLooperThread>>>: new(p1: in_place_t, f: *mut ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorInfiniteLooperThread>>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_while_parked_closure_15);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteWhileParkedClosure<ParkedMutexGuardIfClosure>, ExecuteWhileParkedClosure<ParkedMutexGuardIfClosure>>: new(p1: in_place_t, f: *mut ExecuteWhileParkedClosure<ParkedMutexGuardIfClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_while_parked_closure_6);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteWhileParkedClosure<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>, ExecuteWhileParkedClosure<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>>: new(p1: in_place_t, f: *mut ExecuteWhileParkedClosure<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_while_parked_closure_11);
#[cfg(feature = "testing")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteWhileParkedClosure<GetNextClosure>, ExecuteWhileParkedClosure<GetNextClosure>>: new(p1: in_place_t, f: *mut ExecuteWhileParkedClosure<GetNextClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_while_parked_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteWhileParkedClosure<AwaitCollectionBackgroundClosure>, ExecuteWhileParkedClosure<AwaitCollectionBackgroundClosure>>: new(p1: in_place_t, f: *mut ExecuteWhileParkedClosure<AwaitCollectionBackgroundClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_while_parked_closure_12);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteWhileParkedClosure<ConcurrentBlackAllocationThreadRunClosure>, ExecuteWhileParkedClosure<ConcurrentBlackAllocationThreadRunClosure>>: new(p1: in_place_t, f: *mut ExecuteWhileParkedClosure<ConcurrentBlackAllocationThreadRunClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_while_parked_closure_8);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteWhileParkedClosure<LocalHandlesThreadRunClosure>, ExecuteWhileParkedClosure<LocalHandlesThreadRunClosure>>: new(p1: in_place_t, f: *mut ExecuteWhileParkedClosure<LocalHandlesThreadRunClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_while_parked_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteWhileParkedClosure<ParkedWaitClosure>, ExecuteWhileParkedClosure<ParkedWaitClosure>>: new(p1: in_place_t, f: *mut ExecuteWhileParkedClosure<ParkedWaitClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_while_parked_closure_9);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteWhileParkedClosure<EnterGlobalSafepointScopeClosure>, ExecuteWhileParkedClosure<EnterGlobalSafepointScopeClosure>>: new(p1: in_place_t, f: *mut ExecuteWhileParkedClosure<EnterGlobalSafepointScopeClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_while_parked_closure_10);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteWhileParkedClosure<ParkedMutexGuardClosure>, ExecuteWhileParkedClosure<ParkedMutexGuardClosure>>: new(p1: in_place_t, f: *mut ExecuteWhileParkedClosure<ParkedMutexGuardClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_while_parked_closure_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteWhileParkedClosure<RuntimeWaitUntilBlockedImplClosure>, ExecuteWhileParkedClosure<RuntimeWaitUntilBlockedImplClosure>>: new(p1: in_place_t, f: *mut ExecuteWhileParkedClosure<RuntimeWaitUntilBlockedImplClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_while_parked_closure_13);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2>, ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_24);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<DeinitClosure>, ExecuteMainThreadWhileParkedClosure<DeinitClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<DeinitClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithRawPointer>>, ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithRawPointer>>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithRawPointer>>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_12);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_14);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_9);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_5);
#[cfg(feature = "shell")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure>, ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_17);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_13);
#[cfg(feature = "shell")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<WaitForAllWorkerAndIsolateThreadsClosure>, ExecuteMainThreadWhileParkedClosure<WaitForAllWorkerAndIsolateThreadsClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<WaitForAllWorkerAndIsolateThreadsClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_11);
#[cfg(feature = "shell")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<QuitOnceClosure>, ExecuteMainThreadWhileParkedClosure<QuitOnceClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<QuitOnceClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_4);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_16);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<WaitUntilCompilationJobsDoneClosure>, ExecuteMainThreadWhileParkedClosure<WaitUntilCompilationJobsDoneClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<WaitUntilCompilationJobsDoneClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_8);
#[cfg(feature = "shell")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<JoinAllWorkerAndIsolateThreadsClosure>, ExecuteMainThreadWhileParkedClosure<JoinAllWorkerAndIsolateThreadsClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<JoinAllWorkerAndIsolateThreadsClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_7);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_20);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<IsolateParkOnDisposeWrapperClosure>, ExecuteMainThreadWhileParkedClosure<IsolateParkOnDisposeWrapperClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<IsolateParkOnDisposeWrapperClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_6);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithHandle>>, ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithHandle>>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithHandle>>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_10);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_15);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<SerializeDeserializeAndVerifyForTestingClosure>, ExecuteMainThreadWhileParkedClosure<SerializeDeserializeAndVerifyForTestingClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<SerializeDeserializeAndVerifyForTestingClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_22);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_23);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_21);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_18);
#[cfg(feature = "shell")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<MainClosure>, ExecuteMainThreadWhileParkedClosure<MainClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<MainClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_26);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_19);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_25);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ExecuteMainThreadWhileParkedClosure<AwaitCompileJobsClosure>, ExecuteMainThreadWhileParkedClosure<AwaitCompileJobsClosure>>: new(p1: in_place_t, f: *mut ExecuteMainThreadWhileParkedClosure<AwaitCompileJobsClosure>) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_execute_main_thread_while_parked_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut SleepInSafepointClosure, SleepInSafepointClosure>: new(p1: in_place_t, f: *mut SleepInSafepointClosure) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_sleep_in_safepoint_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut TakeSnapshotClosure, TakeSnapshotClosure>: new(p1: in_place_t, f: *mut TakeSnapshotClosure) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_take_snapshot_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut WriteSnapshotToDiskAfterGCClosure, WriteSnapshotToDiskAfterGCClosure>: new(p1: in_place_t, f: *mut WriteSnapshotToDiskAfterGCClosure) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_write_snapshot_to_disk_after_gc_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut QueryObjectsClosure, QueryObjectsClosure>: new(p1: in_place_t, f: *mut QueryObjectsClosure) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_query_objects_closure);
#[cfg(feature = "cctest")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut ContextSwitchClosure, ContextSwitchClosure>: new(p1: in_place_t, f: *mut ContextSwitchClosure) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_context_switch_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<*mut VerifyMarkingClosure, VerifyMarkingClosure>: new(p1: in_place_t, f: *mut VerifyMarkingClosure) -> Self = FunctionRef::<unsafe fn(usize)>::new_in_place_t_verify_marking_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef_5 as New<*mut FuzzingBitGenInvokeMockClosure, *mut FuzzingBitGenInvokeMockClosure>: new(p1: in_place_t, f: *mut FuzzingBitGenInvokeMockClosure) -> Self = Self::new_in_place_t_invoke_mock_closure_ref);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut RuntimePrintReportClosure, RuntimePrintReportClosure>: new(p1: in_place_t, f: *mut RuntimePrintReportClosure) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_report_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut RuntimePrintReportClosure_2, RuntimePrintReportClosure_2>: new(p1: in_place_t, f: *mut RuntimePrintReportClosure_2) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_report_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl_2, ElementOfImpl<ValueType>>, AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl_2, ElementOfImpl<ValueType>>>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl_2, ElementOfImpl<ValueType>>) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_6);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosureSimd128DomainDomain, AggregatePrinterPrintCorpusValueClosureSimd128DomainDomain>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureSimd128DomainDomain) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_8);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosureI32InRangeImplI32, AggregatePrinterPrintCorpusValueClosureI32InRangeImplI32>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureI32InRangeImplI32) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_15);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosureSimd128, AggregatePrinterPrintCorpusValueClosureSimd128>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureSimd128) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_4);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosure<AggregateOfImplI32Vector, SequenceContainerOfImplI32, InRangeImpl<i32>>, AggregatePrinterPrintCorpusValueClosure<AggregateOfImplI32Vector, SequenceContainerOfImplI32, InRangeImpl<i32>>>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosure<AggregateOfImplI32Vector, SequenceContainerOfImplI32, InRangeImpl<i32>>) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_7);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosureFuzzExtMulPairwiseTree, AggregatePrinterPrintCorpusValueClosureFuzzExtMulPairwiseTree>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureFuzzExtMulPairwiseTree) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_19);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplYes, AggregateOfImplConstructorOfClosure>, AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplYes, AggregateOfImplConstructorOfClosure>>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplYes, AggregateOfImplConstructorOfClosure>) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_28);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosureSimd128DomainArray, AggregatePrinterPrintCorpusValueClosureSimd128DomainArray>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureSimd128DomainArray) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_5);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplFieldType, SequenceContainerOfImplFieldType>, AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplFieldType, SequenceContainerOfImplFieldType>>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplFieldType, SequenceContainerOfImplFieldType>) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_29);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosureWasmOpcode, AggregatePrinterPrintCorpusValueClosureWasmOpcode>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureWasmOpcode) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_20);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode, AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_24);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosureU8SequenceContainerOfImpl, AggregatePrinterPrintCorpusValueClosureU8SequenceContainerOfImpl>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureU8SequenceContainerOfImpl) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_10);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosureU8Domain, AggregatePrinterPrintCorpusValueClosureU8Domain>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureU8Domain) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_21);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModuleGraphSpec, AggregateOfImplDriverActionSpec>, AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModuleGraphSpec, AggregateOfImplDriverActionSpec>>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModuleGraphSpec, AggregateOfImplDriverActionSpec>) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_30);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosureU16, AggregatePrinterPrintCorpusValueClosureU16>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureU16) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_22);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosure<AggregateOfImplStringValue, ArbitraryImplString, Domain<Value>>, AggregatePrinterPrintCorpusValueClosure<AggregateOfImplStringValue, ArbitraryImplString, Domain<Value>>>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosure<AggregateOfImplStringValue, ArbitraryImplString, Domain<Value>>) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_14);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModule, SequenceContainerOfImplModule>, AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModule, SequenceContainerOfImplModule>>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModule, SequenceContainerOfImplModule>) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_18);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplRecursionGroup, SequenceContainerOfImplRecursionGroup>, AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplRecursionGroup, SequenceContainerOfImplRecursionGroup>>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplRecursionGroup, SequenceContainerOfImplRecursionGroup>) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_32);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosureFloat32, AggregatePrinterPrintCorpusValueClosureFloat32>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureFloat32) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_17);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosureSimd128Array, AggregatePrinterPrintCorpusValueClosureSimd128Array>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureSimd128Array) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_23);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl, AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_25);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplFn, MapImplValue>, AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplFn, MapImplValue>>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplFn, MapImplValue>) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_13);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplI32, InRangeImpl<i32>>, AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplI32, InRangeImpl<i32>>>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplI32, InRangeImpl<i32>>) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplTuple, AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplTuple>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplTuple) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_12);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosureU8, AggregatePrinterPrintCorpusValueClosureU8>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureU8) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_11);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosure<AggregateOfImplStringStringSequenceContainerOfImpl, SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplI8InRangeImpl>, AggregatePrinterPrintCorpusValueClosure<AggregateOfImplStringStringSequenceContainerOfImpl, SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplI8InRangeImpl>>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosure<AggregateOfImplStringStringSequenceContainerOfImpl, SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplI8InRangeImpl>) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_9);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosure<AggregateOfImplValType, SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplConstructorOfClosureValType>, AggregatePrinterPrintCorpusValueClosure<AggregateOfImplValType, SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplConstructorOfClosureValType>>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosure<AggregateOfImplValType, SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplConstructorOfClosureValType>) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_26);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplArray, AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplArray>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplArray) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplStringStringBasicString, ArbitraryImplString>, AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplStringStringBasicString, ArbitraryImplString>>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplStringStringBasicString, ArbitraryImplString>) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_3);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosureConstructorOfClosure, AggregatePrinterPrintCorpusValueClosureConstructorOfClosure>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureConstructorOfClosure) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_31);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosure<AggregateOfImplConstructorOfClosure, OneOfImplConstructorOfClosure, ArbitraryImplBool>, AggregatePrinterPrintCorpusValueClosure<AggregateOfImplConstructorOfClosure, OneOfImplConstructorOfClosure, ArbitraryImplBool>>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosure<AggregateOfImplConstructorOfClosure, OneOfImplConstructorOfClosure, ArbitraryImplBool>) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_27);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<*mut AggregatePrinterPrintCorpusValueClosure<AggregateOfImplWasmOpcode, ElementOfImplWasmOpcode, Domain<Float32>>, AggregatePrinterPrintCorpusValueClosure<AggregateOfImplWasmOpcode, ElementOfImplWasmOpcode, Domain<Float32>>>: new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosure<AggregateOfImplWasmOpcode, ElementOfImplWasmOpcode, Domain<Float32>>) -> Self = FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new_in_place_t_print_corpus_value_closure_16);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *const ctrl_t, *mut rt::c_void)> as New<*mut HashtableFreeFunctionsAccessEraseIfClosure, HashtableFreeFunctionsAccessEraseIfClosure>: new(p1: in_place_t, f: *mut HashtableFreeFunctionsAccessEraseIfClosure) -> Self = FunctionRef::<unsafe fn(usize, *const ctrl_t, *mut rt::c_void)>::new_in_place_t_erase_if_closure);
rt::forward!(FunctionRef<unsafe fn(usize, *const ctrl_t, *mut rt::c_void)> as New<*const AssertHashEqConsistentImplClosure, *const AssertHashEqConsistentImplClosure>: new(p1: in_place_t, f: *const AssertHashEqConsistentImplClosure) -> Self = FunctionRef::<unsafe fn(usize, *const ctrl_t, *mut rt::c_void)>::new_in_place_t_assert_hash_eq_consistent_impl_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut FuzzTest)> as New<*mut ListRegisteredTestsClosure, ListRegisteredTestsClosure>: new(p1: in_place_t, f: *mut ListRegisteredTestsClosure) -> Self = FunctionRef::<unsafe fn(usize, *mut FuzzTest)>::new_in_place_t_list_registered_tests_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut FuzzTest)> as New<*mut RunSpecifiedFuzzTestClosure, RunSpecifiedFuzzTestClosure>: new(p1: in_place_t, f: *mut RunSpecifiedFuzzTestClosure) -> Self = FunctionRef::<unsafe fn(usize, *mut FuzzTest)>::new_in_place_t_run_specified_fuzz_test_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut FuzzTest)> as New<*mut RegisterFuzzTestsAsGoogleTestsClosure, RegisterFuzzTestsAsGoogleTestsClosure>: new(p1: in_place_t, f: *mut RegisterFuzzTestsAsGoogleTestsClosure) -> Self = FunctionRef::<unsafe fn(usize, *mut FuzzTest)>::new_in_place_t_register_fuzz_tests_as_google_tests_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, string_view)> as New<*mut RunCommandClosure_2, RunCommandClosure_2>: new(p1: in_place_t, f: *mut RunCommandClosure_2) -> Self = FunctionRef::<unsafe fn(usize, string_view)>::new_in_place_t_run_command_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, string_view)> as New<*mut RunCommandClosure_3, RunCommandClosure_3>: new(p1: in_place_t, f: *mut RunCommandClosure_3) -> Self = FunctionRef::<unsafe fn(usize, string_view)>::new_in_place_t_run_command_closure_3);
rt::forward!(FunctionRef<unsafe fn(usize, string_view, *const Cord)> as New<*mut StatusRepToStringClosure, StatusRepToStringClosure>: new(p1: in_place_t, f: *mut StatusRepToStringClosure) -> Self = FunctionRef::<unsafe fn(usize, string_view, *const Cord)>::new_in_place_t_to_string_closure);
rt::forward!(FunctionRef<unsafe fn(usize, string_view, *const Cord)> as New<*mut SetCodeClosure, SetCodeClosure>: new(p1: in_place_t, f: *mut SetCodeClosure) -> Self = FunctionRef::<unsafe fn(usize, string_view, *const Cord)>::new_in_place_t_set_code_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, string_view, *const Cord)> as New<*mut SetMessageClosure, SetMessageClosure>: new(p1: in_place_t, f: *mut SetMessageClosure) -> Self = FunctionRef::<unsafe fn(usize, string_view, *const Cord)>::new_in_place_t_set_message_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, string_view, usize, *mut FuzzTestFuzzerImplInput)> as New<*mut TryReadCorpusFromFilesClosure, TryReadCorpusFromFilesClosure>: new(p1: in_place_t, f: *mut TryReadCorpusFromFilesClosure) -> Self = FunctionRef::<unsafe fn(usize, string_view, usize, *mut FuzzTestFuzzerImplInput)>::new_in_place_t_try_read_corpus_from_files_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, string_view, usize, *mut FuzzTestFuzzerImplInput)> as New<*mut PopulateFromSeedsClosure, PopulateFromSeedsClosure>: new(p1: in_place_t, f: *mut PopulateFromSeedsClosure) -> Self = FunctionRef::<unsafe fn(usize, string_view, usize, *mut FuzzTestFuzzerImplInput)>::new_in_place_t_populate_from_seeds_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, string_view, usize, *mut FuzzTestFuzzerImplInput)> as New<*mut ReadReproducerToMinimizeClosure, ReadReproducerToMinimizeClosure>: new(p1: in_place_t, f: *mut ReadReproducerToMinimizeClosure) -> Self = FunctionRef::<unsafe fn(usize, string_view, usize, *mut FuzzTestFuzzerImplInput)>::new_in_place_t_read_reproducer_to_minimize_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, string_view, usize, *mut FuzzTestFuzzerImplInput)> as New<*mut MinimizeCorpusIfInMinimizationModeClosure, MinimizeCorpusIfInMinimizationModeClosure>: new(p1: in_place_t, f: *mut MinimizeCorpusIfInMinimizationModeClosure) -> Self = FunctionRef::<unsafe fn(usize, string_view, usize, *mut FuzzTestFuzzerImplInput)>::new_in_place_t_minimize_corpus_if_in_minimization_mode_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, string_view, usize, *mut FuzzTestFuzzerImplInput)> as New<*mut __bind_front_t<*mut FuzzTestFuzzerImpl, TupleMemberPtr<*mut FuzzTestFuzzerImpl>>, *mut __bind_front_t<*mut FuzzTestFuzzerImpl, TupleMemberPtr<*mut FuzzTestFuzzerImpl>>>: new(p1: in_place_t, f: *mut __bind_front_t<*mut FuzzTestFuzzerImpl, TupleMemberPtr<*mut FuzzTestFuzzerImpl>>) -> Self = FunctionRef::<unsafe fn(usize, string_view, usize, *mut FuzzTestFuzzerImplInput)>::new_in_place_t_member);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize, i32)> as New<*const WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure, *const WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure>: new(p1: in_place_t, f: *const WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure) -> Self = FunctionRef::<unsafe fn(usize, usize, i32)>::new_in_place_t_build_wasm_stack_entry_wrapper_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize, i32)> as New<*const WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2, *const WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2>: new(p1: in_place_t, f: *const WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2) -> Self = FunctionRef::<unsafe fn(usize, usize, i32)>::new_in_place_t_build_wasm_stack_entry_wrapper_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize, i32)> as New<*const IterateWasmFXRootsClosure, *const IterateWasmFXRootsClosure>: new(p1: in_place_t, f: *const IterateWasmFXRootsClosure) -> Self = FunctionRef::<unsafe fn(usize, usize, i32)>::new_in_place_t_iterate_wasm_fx_roots_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize, i32)> as New<*const GetBufferSizeAndAlignmentForClosure<CanonicalValueType>, *const GetBufferSizeAndAlignmentForClosure<CanonicalValueType>>: new(p1: in_place_t, f: *const GetBufferSizeAndAlignmentForClosure<CanonicalValueType>) -> Self = FunctionRef::<unsafe fn(usize, usize, i32)>::new_in_place_t_get_buffer_size_and_alignment_for_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize, i32)> as New<*const GetBufferSizeAndAlignmentForClosure<ValueType>, *const GetBufferSizeAndAlignmentForClosure<ValueType>>: new(p1: in_place_t, f: *const GetBufferSizeAndAlignmentForClosure<ValueType>) -> Self = FunctionRef::<unsafe fn(usize, usize, i32)>::new_in_place_t_get_buffer_size_and_alignment_for_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize, i32)> as New<*const ContBindClosure, *const ContBindClosure>: new(p1: in_place_t, f: *const ContBindClosure) -> Self = FunctionRef::<unsafe fn(usize, usize, i32)>::new_in_place_t_cont_bind_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize, i32)> as New<*const UnpackResumeReturnsClosure, *const UnpackResumeReturnsClosure>: new(p1: in_place_t, f: *const UnpackResumeReturnsClosure) -> Self = FunctionRef::<unsafe fn(usize, usize, i32)>::new_in_place_t_unpack_resume_returns_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize, i32)> as New<*const ResumeClosure, *const ResumeClosure>: new(p1: in_place_t, f: *const ResumeClosure) -> Self = FunctionRef::<unsafe fn(usize, usize, i32)>::new_in_place_t_resume_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize, i32)> as New<*const ResumeHandlerClosure, *const ResumeHandlerClosure>: new(p1: in_place_t, f: *const ResumeHandlerClosure) -> Self = FunctionRef::<unsafe fn(usize, usize, i32)>::new_in_place_t_resume_handler_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize, i32)> as New<*const TurboshaftGraphBuildingInterfaceSwitchClosure, *const TurboshaftGraphBuildingInterfaceSwitchClosure>: new(p1: in_place_t, f: *const TurboshaftGraphBuildingInterfaceSwitchClosure) -> Self = FunctionRef::<unsafe fn(usize, usize, i32)>::new_in_place_t_switch_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize, i32)> as New<*const TurboshaftGraphBuildingInterfaceSuspendClosure, *const TurboshaftGraphBuildingInterfaceSuspendClosure>: new(p1: in_place_t, f: *const TurboshaftGraphBuildingInterfaceSuspendClosure) -> Self = FunctionRef::<unsafe fn(usize, usize, i32)>::new_in_place_t_suspend_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize, i32)> as New<*const TurboshaftGraphBuildingInterfaceSuspendClosure_2, *const TurboshaftGraphBuildingInterfaceSuspendClosure_2>: new(p1: in_place_t, f: *const TurboshaftGraphBuildingInterfaceSuspendClosure_2) -> Self = FunctionRef::<unsafe fn(usize, usize, i32)>::new_in_place_t_suspend_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, u8, u8)> as New<*const SkipUntilOneOfMasked3Closure, *const SkipUntilOneOfMasked3Closure>: new(p1: in_place_t, f: *const SkipUntilOneOfMasked3Closure) -> Self = FunctionRef::<unsafe fn(usize, u8, u8)>::new_in_place_t_skip_until_one_of_masked3_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, u8, u8)> as New<*const SkipUntilBitInTableClosure, *const SkipUntilBitInTableClosure>: new(p1: in_place_t, f: *const SkipUntilBitInTableClosure) -> Self = FunctionRef::<unsafe fn(usize, u8, u8)>::new_in_place_t_skip_until_bit_in_table_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut rt::c_void, usize)> as New<*mut FuzzingBitGenInvokeMockClosure_2, FuzzingBitGenInvokeMockClosure_2>: new(p1: in_place_t, f: *mut FuzzingBitGenInvokeMockClosure_2) -> Self = FunctionRef::<unsafe fn(usize, *mut rt::c_void, usize)>::new_in_place_t_invoke_mock_closure);

pub trait New<T, F>: Sized {
    unsafe fn new(p1: in_place_t, f: T) -> Self;
}
