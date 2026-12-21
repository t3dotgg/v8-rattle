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

use crate::lib::absl::functional::internal::function_ref::VoidPtr;
use crate::lib::absl::strings::cord::Cord;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::src::common::globals::CreateArgumentsType;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey, HashKeyI32I32, HashKeyU32, HashKeyUsize, HashKeyWasmCodePointer,
};
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::StartThreadForTaskAndJoinClosure;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKeyBinding, HashKeyNode, HashKeyScope,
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
use crate::third_party::fuzztest::src::fuzztest::fuzzing_bit_gen::InvokeMockClosure;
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
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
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
    TryReadCorpusFromFilesClosure,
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
use crate::src::base::functional::function_ref::{Call, CallFloat32};
#[cfg(feature = "v8")]
use crate::src::common::operation::Operation;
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
use crate::src::heap::collection_barrier::AwaitCollectionBackgroundClosure;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::object_allocator::OutOfLineAllocateImplClosure;
#[cfg(feature = "v8")]
use crate::src::heap::factory::Factory;
#[cfg(feature = "v8")]
use crate::src::heap::factory_base::NewJSDispatchHandleClosure;
#[cfg(feature = "v8")]
use crate::src::heap::heap::AllocateExternalBackingStoreClosure;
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
    BuildElementLoadOnJSArrayOrJSObjectClosure, MaglevGraphBuilder,
    MaglevGraphBuilderBuildVirtualArgumentsObjectClosure, MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2,
    MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3, MaglevGraphBuilderClosure, MaglevGraphBuilderClosure_2,
    MaglevGraphBuilderTryBuildNewConsStringClosure, MaglevGraphBuilderTryBuildNewConsStringClosure_2,
    MaglevGraphBuilderTryBuildProxyPropertyAccessClosure, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2,
    MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3, MaglevGraphBuilderTryReduceArrayForEachClosure,
    MaglevGraphBuilderTryReduceArrayForEachClosure_2, MaglevGraphBuilderTryReduceArrayMapClosure,
    MaglevGraphBuilderTryReduceArrayMapClosure_2, MaglevGraphBuilderTryReduceArrayMapClosure_3,
    MaglevGraphBuilderTryReduceArrayMapClosure_4, MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure,
    MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2,
    MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3, MaglevGraphBuilderVisitCompareOperationClosure,
    MaglevGraphBuilderVisitCompareOperationClosure_2, MaglevGraphBuilderVisitCompareOperationClosure_3,
    MaglevGraphBuilderVisitCompareOperationClosure_4, MaglevGraphBuilderVisitCompareOperationClosure_5,
    MaglevGraphBuilderVisitCompareOperationClosure_6, TryBuildElementAccessOnStringClosure,
    TryBuildElementAccessOnTypedArrayClosure, TryBuildNamedAccessClosure,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_optimizer::{MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::{
    BranchBuilder, BranchResult, MaglevReducerBuildFloat64SignClosure, MaglevReducerBuildFloat64SignClosure_2,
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
use crate::src::runtime::runtime_test::RuntimeWaitUntilBlockedImplClosure;
#[cfg(feature = "v8")]
use crate::src::snapshot::snapshot::SerializeDeserializeAndVerifyForTestingClosure;
#[cfg(feature = "v8")]
use crate::src::wasm::stacks::GetBufferSizeAndAlignmentForClosure;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalValueType, ValueType};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKeyAbort, HashKeyAllocateElementsArray, HashKeyAllocateOp, HashKeyAllocationBlock, HashKeyArgumentsElements,
    HashKeyArgumentsLength, HashKeyAssertInt32, HashKeyAssertPeeled, HashKeyAssertRangeFloat64,
    HashKeyAssertRangeInt32, HashKeyAssumeMap, HashKeyAssumeType, HashKeyAstRawString, HashKeyBasePage,
    HashKeyBasicBlock, HashKeyBigIntBinaryOperation, HashKeyBigIntCompare, HashKeyBigIntNegate, HashKeyBlock,
    HashKeyBlockIndex, HashKeyBranchIfFloat64Compare, HashKeyBranchIfFloat64IsHole,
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
    HashKeyHasInPrototypeChain, HashKeyHeapConstant, HashKeyHeapObjectHeader, HashKeyHoleyFloat64Constant,
    HashKeyHoleyFloat64IsUndefinedOrHole, HashKeyHoleyFloat64ToTagged, HashKeyIdentity, HashKeyInitialValue,
    HashKeyInlinedAllocation, HashKeyInstruction, HashKeyInt32AbsWithOverflow, HashKeyInt32Add,
    HashKeyInt32AddWithOverflow, HashKeyInt32BitwiseAnd, HashKeyInt32BitwiseNot, HashKeyInt32BitwiseOr,
    HashKeyInt32BitwiseXor, HashKeyInt32Compare, HashKeyInt32Constant, HashKeyInt32CountLeadingZeros,
    HashKeyInt32Decrement, HashKeyInt32DecrementWithOverflow, HashKeyInt32Divide, HashKeyInt32DivideWithOverflow,
    HashKeyInt32Increment, HashKeyInt32IncrementWithOverflow, HashKeyInt32ModulusWithOverflow, HashKeyInt32Multiply,
    HashKeyInt32MultiplyOverflownBits, HashKeyInt32MultiplyWithOverflow, HashKeyInt32NegateWithOverflow,
    HashKeyInt32ShiftLeft, HashKeyInt32ShiftRight, HashKeyInt32ShiftRightLogical, HashKeyInt32Subtract,
    HashKeyInt32SubtractWithOverflow, HashKeyInt32ToBoolean, HashKeyInt32ToNumber, HashKeyInt32ToString,
    HashKeyInt32ToUint8Clamped, HashKeyIntPtrConstant, HashKeyIntPtrToBoolean, HashKeyIntPtrToNumber, HashKeyIsolate,
    HashKeyJSObject, HashKeyJump, HashKeyJumpLoop, HashKeyLoadContextSlot, HashKeyLoadContextSlotNoCells,
    HashKeyLoadDataViewByteLength, HashKeyLoadDataViewDataPointer, HashKeyLoadDictionaryField,
    HashKeyLoadDoubleConstantTypedArrayElement, HashKeyLoadDoubleDataViewElement, HashKeyLoadDoubleTypedArrayElement,
    HashKeyLoadEnumCacheLength, HashKeyLoadFixedArrayElement, HashKeyLoadFixedDoubleArrayElement, HashKeyLoadFloat64,
    HashKeyLoadGlobal, HashKeyLoadHoleyFixedDoubleArrayElement, HashKeyLoadInt32, HashKeyLoadInt32DataViewElement,
    HashKeyLoadNamedFromSuperGeneric, HashKeyLoadNamedGeneric, HashKeyLoadSignedIntConstantTypedArrayElement,
    HashKeyLoadSignedIntTypedArrayElement, HashKeyLoadTaggedField, HashKeyLoadTaggedFieldByFieldIndex,
    HashKeyLoadTaggedField_2, HashKeyLoadTypedArrayLength, HashKeyLoadUint32DataViewElement,
    HashKeyLoadUnsignedIntConstantTypedArrayElement, HashKeyLoadUnsignedIntTypedArrayElement, HashKeyLogicalNot,
    HashKeyMajorGCForCompilerTesting, HashKeyMapPrototypeGet, HashKeyMapPrototypeGetInt32Key,
    HashKeyMaybeGrowFastElements, HashKeyMemoryAddress, HashKeyMigrateMapIfNeeded, HashKeyNewConsString,
    HashKeyNodeBase, HashKeyNone, HashKeyNormalPage, HashKeyNumberToString, HashKeyObjectField, HashKeyObjectIsArray,
    HashKeyOpIndex, HashKeyOpIndexPair, HashKeyPackNode, HashKeyPhi, HashKeyPhiPair, HashKeyPhi_2,
    HashKeyProcessWasmArgument, HashKeyReduceInterruptBudgetForLoop, HashKeyReduceInterruptBudgetForReturn,
    HashKeyRegisterInput, HashKeyRestLength, HashKeyRetain, HashKeyReturn, HashKeyReturnedValue, HashKeyRootConstant,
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
    HashKeyUnwrapStringWrapper, HashKeyUpdateJSArrayLength, HashKeyValueNode, HashKeyValueNodePair,
    HashKeyVirtualObject, HashKeyVirtualObject_2, HashKeyWeakMapPrototypeGet,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::StringHash;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::__bind_front_t;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKeyI32U32, HashKeyI8, HashKeyU16, HashKeyU8,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinterPrintCorpusValueClosure, AggregatePrinterPrintCorpusValueClosure_2,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::str_format::FormatRawSink;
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

rt::keeps!([T: Copy] FunctionRef<T> = T, ptr, invoker);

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

impl<T: Copy> FunctionRef<T> {
    /// Constructs a FunctionRef from any invocable type.
    #[inline]
    pub unsafe fn new<F: Copy, U: Copy>(f: Ptr<U>) -> Self
    where
        Self: New<U, F>,
    {
        <Self as New<U, F>>::new(IN_PLACE, f)
    }
}

impl<T: Copy> FunctionRef<unsafe fn(usize) -> T> {
    /// Call the underlying object.
    #[inline]
    pub unsafe fn call(self) -> T { rt::known(self.invoker)(rt::same_bytes(self.ptr)) }
}

#[cfg(feature = "v8")]
impl<T: Copy> FunctionRef<unsafe fn(usize, *mut ValueNode) -> T> {
    #[inline]
    pub unsafe fn call_value_node(self, args: Ptr<ValueNode>) -> T {
        rt::known(self.invoker)(rt::same_bytes(self.ptr), args.raw())
    }
}

impl<T: Copy, U: Copy> FunctionRef<unsafe fn(usize, T) -> U> {
    #[inline]
    pub unsafe fn call_2(self, args: T) -> U { rt::known(self.invoker)(rt::same_bytes(self.ptr), args) }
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
        self,
        ret: Ptr<T>,
        args: JSFunctionRef,
        args_2: Ptr<ValueNode>,
        args_3: Ptr<ValueNode>,
        args_4: Ptr<ValueNode>,
        args_5: Ptr<ValueNode>,
        args_6: Ptr<ValueNode>,
        args_7: Ptr<ValueNode>,
    ) {
        rt::known(self.invoker)(
            ret.raw(),
            rt::same_bytes(self.ptr),
            rt::same_bytes(args),
            args_2.raw(),
            args_3.raw(),
            args_4.raw(),
            args_5.raw(),
            args_6.raw(),
            args_7.raw(),
        );
    }
}

impl FunctionRef<unsafe fn(usize, *const ctrl_t, *mut rt::c_void)> {
    #[inline]
    pub unsafe fn call_ctrl_t(self, args: Ptr<ctrl_t>, args_2: Ptr<rt::c_void>) {
        rt::known(self.invoker)(rt::same_bytes(self.ptr), args.raw(), args_2.raw());
    }
}

impl<T: Copy> FunctionRef<unsafe fn(usize, T)> {
    #[inline]
    pub unsafe fn call_3(self, args: T) { rt::known(self.invoker)(rt::same_bytes(self.ptr), args); }
}

impl<T: Copy, U: Copy> FunctionRef<unsafe fn(usize, T, U)> {
    #[inline]
    pub unsafe fn call_4(self, args: T, args_2: U) { rt::known(self.invoker)(rt::same_bytes(self.ptr), args, args_2); }
}

impl FunctionRef<unsafe fn(usize, string_view, *const Cord)> {
    #[inline]
    pub unsafe fn call_string_view(self, args: string_view, args_2: Ptr<Cord>) {
        rt::known(self.invoker)(rt::same_bytes(self.ptr), args, args_2.raw());
    }
}

#[cfg(feature = "unittests")]
rt::forward!(FunctionRef_2 as New<ForEachInputClosure, ForEachInputClosure>: new(p1: in_place_t, f: Ptr<ForEachInputClosure>) -> Self = Self::new_in_place_t_for_each_input_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> bool> as New<OutOfLineAllocateImplClosure, Ptr<OutOfLineAllocateImplClosure>>: new(p1: in_place_t, f: Ptr<OutOfLineAllocateImplClosure>) -> Self = Self::new_in_place_t_out_of_line_allocate_impl_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> bool> as New<NewJSDispatchHandleClosure<LocalFactory>, Ptr<NewJSDispatchHandleClosure<LocalFactory>>>: new(p1: in_place_t, f: Ptr<NewJSDispatchHandleClosure<LocalFactory>>) -> Self = Self::new_in_place_t_new_js_dispatch_handle_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> bool> as New<NewJSDispatchHandleClosure<Factory>, Ptr<NewJSDispatchHandleClosure<Factory>>>: new(p1: in_place_t, f: Ptr<NewJSDispatchHandleClosure<Factory>>) -> Self = Self::new_in_place_t_new_js_dispatch_handle_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> bool> as New<AllocateExternalBackingStoreClosure, Ptr<AllocateExternalBackingStoreClosure>>: new(p1: in_place_t, f: Ptr<AllocateExternalBackingStoreClosure>) -> Self = Self::new_in_place_t_allocate_external_backing_store_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> bool> as New<BackingStoreTryAllocateAndPartiallyCommitMemoryClosure, Ptr<BackingStoreTryAllocateAndPartiallyCommitMemoryClosure>>: new(p1: in_place_t, f: Ptr<BackingStoreTryAllocateAndPartiallyCommitMemoryClosure>) -> Self = Self::new_in_place_t_try_allocate_and_partially_commit_memory_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> bool> as New<BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2, Ptr<BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2>>: new(p1: in_place_t, f: Ptr<BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2>) -> Self = Self::new_in_place_t_try_allocate_and_partially_commit_memory_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyHeapObjectHeader, HashKeyHeapObjectHeader>: new(p1: in_place_t, f: Ptr<HashKeyHeapObjectHeader>) -> Self = Self::new_in_place_t_hash_eq_hash);
#[cfg(feature = "redline")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBinding, HashKeyBinding>: new(p1: in_place_t, f: Ptr<HashKeyBinding>) -> Self = Self::new_in_place_t_hash_eq_hash_3);
#[cfg(feature = "redline")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyNode, HashKeyNode>: new(p1: in_place_t, f: Ptr<HashKeyNode>) -> Self = Self::new_in_place_t_hash_eq_hash_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyAstRawString, HashKeyAstRawString>: new(p1: in_place_t, f: Ptr<HashKeyAstRawString>) -> Self = Self::new_in_place_t_hash_eq_hash_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInstruction, HashKeyInstruction>: new(p1: in_place_t, f: Ptr<HashKeyInstruction>) -> Self = Self::new_in_place_t_hash_eq_hash_6);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyAllocateOp, HashKeyAllocateOp>: new(p1: in_place_t, f: Ptr<HashKeyAllocateOp>) -> Self = Self::new_in_place_t_hash_eq_hash_7);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyPackNode, HashKeyPackNode>: new(p1: in_place_t, f: Ptr<HashKeyPackNode>) -> Self = Self::new_in_place_t_hash_eq_hash_8);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBasicBlock, HashKeyBasicBlock>: new(p1: in_place_t, f: Ptr<HashKeyBasicBlock>) -> Self = Self::new_in_place_t_hash_eq_hash_9);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyNodeBase, HashKeyNodeBase>: new(p1: in_place_t, f: Ptr<HashKeyNodeBase>) -> Self = Self::new_in_place_t_hash_eq_hash_10);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyDFAState, HashKeyDFAState>: new(p1: in_place_t, f: Ptr<HashKeyDFAState>) -> Self = Self::new_in_place_t_hash_eq_hash_12);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyRegexp, HashKeyRegexp>: new(p1: in_place_t, f: Ptr<HashKeyRegexp>) -> Self = Self::new_in_place_t_hash_eq_hash_13);
#[cfg(feature = "redline")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyScope, HashKeyScope>: new(p1: in_place_t, f: Ptr<HashKeyScope>) -> Self = Self::new_in_place_t_hash_eq_hash_15);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyIsolate, HashKeyIsolate>: new(p1: in_place_t, f: Ptr<HashKeyIsolate>) -> Self = Self::new_in_place_t_hash_eq_hash_16);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyNormalPage, HashKeyNormalPage>: new(p1: in_place_t, f: Ptr<HashKeyNormalPage>) -> Self = Self::new_in_place_t_hash_eq_hash_17);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBlock, HashKeyBlock>: new(p1: in_place_t, f: Ptr<HashKeyBlock>) -> Self = Self::new_in_place_t_hash_eq_hash_18);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyDeoptFrame, HashKeyDeoptFrame>: new(p1: in_place_t, f: Ptr<HashKeyDeoptFrame>) -> Self = Self::new_in_place_t_hash_eq_hash_20);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInlinedAllocation, HashKeyInlinedAllocation>: new(p1: in_place_t, f: Ptr<HashKeyInlinedAllocation>) -> Self = Self::new_in_place_t_hash_eq_hash_21);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadTaggedField, HashKeyLoadTaggedField>: new(p1: in_place_t, f: Ptr<HashKeyLoadTaggedField>) -> Self = Self::new_in_place_t_hash_eq_hash_22);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyAbort, HashKeyAbort>: new(p1: in_place_t, f: Ptr<HashKeyAbort>) -> Self = Self::new_in_place_t_hash_eq_hash_23);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyAllocateElementsArray, HashKeyAllocateElementsArray>: new(p1: in_place_t, f: Ptr<HashKeyAllocateElementsArray>) -> Self = Self::new_in_place_t_hash_eq_hash_24);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyAllocationBlock, HashKeyAllocationBlock>: new(p1: in_place_t, f: Ptr<HashKeyAllocationBlock>) -> Self = Self::new_in_place_t_hash_eq_hash_25);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyArgumentsElements, HashKeyArgumentsElements>: new(p1: in_place_t, f: Ptr<HashKeyArgumentsElements>) -> Self = Self::new_in_place_t_hash_eq_hash_26);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyArgumentsLength, HashKeyArgumentsLength>: new(p1: in_place_t, f: Ptr<HashKeyArgumentsLength>) -> Self = Self::new_in_place_t_hash_eq_hash_27);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyAssertInt32, HashKeyAssertInt32>: new(p1: in_place_t, f: Ptr<HashKeyAssertInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_28);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyAssertPeeled, HashKeyAssertPeeled>: new(p1: in_place_t, f: Ptr<HashKeyAssertPeeled>) -> Self = Self::new_in_place_t_hash_eq_hash_29);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyAssertRangeFloat64, HashKeyAssertRangeFloat64>: new(p1: in_place_t, f: Ptr<HashKeyAssertRangeFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_30);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyAssertRangeInt32, HashKeyAssertRangeInt32>: new(p1: in_place_t, f: Ptr<HashKeyAssertRangeInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_31);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyAssumeMap, HashKeyAssumeMap>: new(p1: in_place_t, f: Ptr<HashKeyAssumeMap>) -> Self = Self::new_in_place_t_hash_eq_hash_32);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyAssumeType, HashKeyAssumeType>: new(p1: in_place_t, f: Ptr<HashKeyAssumeType>) -> Self = Self::new_in_place_t_hash_eq_hash_33);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBigIntBinaryOperation, HashKeyBigIntBinaryOperation>: new(p1: in_place_t, f: Ptr<HashKeyBigIntBinaryOperation>) -> Self = Self::new_in_place_t_hash_eq_hash_34);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBigIntCompare, HashKeyBigIntCompare>: new(p1: in_place_t, f: Ptr<HashKeyBigIntCompare>) -> Self = Self::new_in_place_t_hash_eq_hash_35);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBigIntNegate, HashKeyBigIntNegate>: new(p1: in_place_t, f: Ptr<HashKeyBigIntNegate>) -> Self = Self::new_in_place_t_hash_eq_hash_36);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBranchIfFloat64Compare, HashKeyBranchIfFloat64Compare>: new(p1: in_place_t, f: Ptr<HashKeyBranchIfFloat64Compare>) -> Self = Self::new_in_place_t_hash_eq_hash_37);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBranchIfFloat64IsHole, HashKeyBranchIfFloat64IsHole>: new(p1: in_place_t, f: Ptr<HashKeyBranchIfFloat64IsHole>) -> Self = Self::new_in_place_t_hash_eq_hash_38);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBranchIfFloat64IsUndefinedOrHole, HashKeyBranchIfFloat64IsUndefinedOrHole>: new(p1: in_place_t, f: Ptr<HashKeyBranchIfFloat64IsUndefinedOrHole>) -> Self = Self::new_in_place_t_hash_eq_hash_39);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBranchIfFloat64ToBooleanTrue, HashKeyBranchIfFloat64ToBooleanTrue>: new(p1: in_place_t, f: Ptr<HashKeyBranchIfFloat64ToBooleanTrue>) -> Self = Self::new_in_place_t_hash_eq_hash_40);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBranchIfHoleyFloat64ToBooleanTrue, HashKeyBranchIfHoleyFloat64ToBooleanTrue>: new(p1: in_place_t, f: Ptr<HashKeyBranchIfHoleyFloat64ToBooleanTrue>) -> Self = Self::new_in_place_t_hash_eq_hash_41);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBranchIfInt32BitwiseAndNonZero, HashKeyBranchIfInt32BitwiseAndNonZero>: new(p1: in_place_t, f: Ptr<HashKeyBranchIfInt32BitwiseAndNonZero>) -> Self = Self::new_in_place_t_hash_eq_hash_42);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBranchIfInt32Compare, HashKeyBranchIfInt32Compare>: new(p1: in_place_t, f: Ptr<HashKeyBranchIfInt32Compare>) -> Self = Self::new_in_place_t_hash_eq_hash_43);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBranchIfInt32ToBooleanTrue, HashKeyBranchIfInt32ToBooleanTrue>: new(p1: in_place_t, f: Ptr<HashKeyBranchIfInt32ToBooleanTrue>) -> Self = Self::new_in_place_t_hash_eq_hash_44);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBranchIfIntPtrToBooleanTrue, HashKeyBranchIfIntPtrToBooleanTrue>: new(p1: in_place_t, f: Ptr<HashKeyBranchIfIntPtrToBooleanTrue>) -> Self = Self::new_in_place_t_hash_eq_hash_45);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBranchIfJSReceiver, HashKeyBranchIfJSReceiver>: new(p1: in_place_t, f: Ptr<HashKeyBranchIfJSReceiver>) -> Self = Self::new_in_place_t_hash_eq_hash_46);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBranchIfReferenceEqual, HashKeyBranchIfReferenceEqual>: new(p1: in_place_t, f: Ptr<HashKeyBranchIfReferenceEqual>) -> Self = Self::new_in_place_t_hash_eq_hash_47);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBranchIfRootConstant, HashKeyBranchIfRootConstant>: new(p1: in_place_t, f: Ptr<HashKeyBranchIfRootConstant>) -> Self = Self::new_in_place_t_hash_eq_hash_48);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBranchIfSmi, HashKeyBranchIfSmi>: new(p1: in_place_t, f: Ptr<HashKeyBranchIfSmi>) -> Self = Self::new_in_place_t_hash_eq_hash_49);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBranchIfToBooleanTrue, HashKeyBranchIfToBooleanTrue>: new(p1: in_place_t, f: Ptr<HashKeyBranchIfToBooleanTrue>) -> Self = Self::new_in_place_t_hash_eq_hash_50);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBranchIfTypedArrayBounds, HashKeyBranchIfTypedArrayBounds>: new(p1: in_place_t, f: Ptr<HashKeyBranchIfTypedArrayBounds>) -> Self = Self::new_in_place_t_hash_eq_hash_51);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBranchIfUint32Compare, HashKeyBranchIfUint32Compare>: new(p1: in_place_t, f: Ptr<HashKeyBranchIfUint32Compare>) -> Self = Self::new_in_place_t_hash_eq_hash_52);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBranchIfUndefinedOrNull, HashKeyBranchIfUndefinedOrNull>: new(p1: in_place_t, f: Ptr<HashKeyBranchIfUndefinedOrNull>) -> Self = Self::new_in_place_t_hash_eq_hash_53);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBranchIfUndetectable, HashKeyBranchIfUndetectable>: new(p1: in_place_t, f: Ptr<HashKeyBranchIfUndetectable>) -> Self = Self::new_in_place_t_hash_eq_hash_54);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBuiltinStringFromCharCode, HashKeyBuiltinStringFromCharCode>: new(p1: in_place_t, f: Ptr<HashKeyBuiltinStringFromCharCode>) -> Self = Self::new_in_place_t_hash_eq_hash_55);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt, HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt>: new(p1: in_place_t, f: Ptr<HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt>) -> Self = Self::new_in_place_t_hash_eq_hash_56);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCall, HashKeyCall>: new(p1: in_place_t, f: Ptr<HashKeyCall>) -> Self = Self::new_in_place_t_hash_eq_hash_57);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCallBuiltin, HashKeyCallBuiltin>: new(p1: in_place_t, f: Ptr<HashKeyCallBuiltin>) -> Self = Self::new_in_place_t_hash_eq_hash_58);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCallForwardVarargs, HashKeyCallForwardVarargs>: new(p1: in_place_t, f: Ptr<HashKeyCallForwardVarargs>) -> Self = Self::new_in_place_t_hash_eq_hash_59);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCallKnownApiFunction, HashKeyCallKnownApiFunction>: new(p1: in_place_t, f: Ptr<HashKeyCallKnownApiFunction>) -> Self = Self::new_in_place_t_hash_eq_hash_60);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCallKnownBuiltin, HashKeyCallKnownBuiltin>: new(p1: in_place_t, f: Ptr<HashKeyCallKnownBuiltin>) -> Self = Self::new_in_place_t_hash_eq_hash_61);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCallKnownJSFunction, HashKeyCallKnownJSFunction>: new(p1: in_place_t, f: Ptr<HashKeyCallKnownJSFunction>) -> Self = Self::new_in_place_t_hash_eq_hash_62);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCallRuntime, HashKeyCallRuntime>: new(p1: in_place_t, f: Ptr<HashKeyCallRuntime>) -> Self = Self::new_in_place_t_hash_eq_hash_63);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCallSelf, HashKeyCallSelf>: new(p1: in_place_t, f: Ptr<HashKeyCallSelf>) -> Self = Self::new_in_place_t_hash_eq_hash_64);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCallWithArrayLike, HashKeyCallWithArrayLike>: new(p1: in_place_t, f: Ptr<HashKeyCallWithArrayLike>) -> Self = Self::new_in_place_t_hash_eq_hash_65);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCallWithSpread, HashKeyCallWithSpread>: new(p1: in_place_t, f: Ptr<HashKeyCallWithSpread>) -> Self = Self::new_in_place_t_hash_eq_hash_66);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyChangeFloat64ToHoleyFloat64, HashKeyChangeFloat64ToHoleyFloat64>: new(p1: in_place_t, f: Ptr<HashKeyChangeFloat64ToHoleyFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_67);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyChangeInt32ToFloat64, HashKeyChangeInt32ToFloat64>: new(p1: in_place_t, f: Ptr<HashKeyChangeInt32ToFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_68);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyChangeInt32ToHoleyFloat64, HashKeyChangeInt32ToHoleyFloat64>: new(p1: in_place_t, f: Ptr<HashKeyChangeInt32ToHoleyFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_69);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyChangeIntPtrToFloat64, HashKeyChangeIntPtrToFloat64>: new(p1: in_place_t, f: Ptr<HashKeyChangeIntPtrToFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_70);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyChangeUint32ToFloat64, HashKeyChangeUint32ToFloat64>: new(p1: in_place_t, f: Ptr<HashKeyChangeUint32ToFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_71);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyChangeUint32ToHoleyFloat64, HashKeyChangeUint32ToHoleyFloat64>: new(p1: in_place_t, f: Ptr<HashKeyChangeUint32ToHoleyFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_72);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckCacheIndicesNotCleared, HashKeyCheckCacheIndicesNotCleared>: new(p1: in_place_t, f: Ptr<HashKeyCheckCacheIndicesNotCleared>) -> Self = Self::new_in_place_t_hash_eq_hash_73);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckConstructResult, HashKeyCheckConstructResult>: new(p1: in_place_t, f: Ptr<HashKeyCheckConstructResult>) -> Self = Self::new_in_place_t_hash_eq_hash_74);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckDerivedConstructResult, HashKeyCheckDerivedConstructResult>: new(p1: in_place_t, f: Ptr<HashKeyCheckDerivedConstructResult>) -> Self = Self::new_in_place_t_hash_eq_hash_75);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckDetectableCallable, HashKeyCheckDetectableCallable>: new(p1: in_place_t, f: Ptr<HashKeyCheckDetectableCallable>) -> Self = Self::new_in_place_t_hash_eq_hash_76);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckDynamicValue, HashKeyCheckDynamicValue>: new(p1: in_place_t, f: Ptr<HashKeyCheckDynamicValue>) -> Self = Self::new_in_place_t_hash_eq_hash_77);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckFloat64IsSmi, HashKeyCheckFloat64IsSmi>: new(p1: in_place_t, f: Ptr<HashKeyCheckFloat64IsSmi>) -> Self = Self::new_in_place_t_hash_eq_hash_78);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckFloat64SameValue, HashKeyCheckFloat64SameValue>: new(p1: in_place_t, f: Ptr<HashKeyCheckFloat64SameValue>) -> Self = Self::new_in_place_t_hash_eq_hash_79);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckHeapObject, HashKeyCheckHeapObject>: new(p1: in_place_t, f: Ptr<HashKeyCheckHeapObject>) -> Self = Self::new_in_place_t_hash_eq_hash_80);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckHoleyFloat64IsSmi, HashKeyCheckHoleyFloat64IsSmi>: new(p1: in_place_t, f: Ptr<HashKeyCheckHoleyFloat64IsSmi>) -> Self = Self::new_in_place_t_hash_eq_hash_81);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckHoleyFloat64NotHoleOrUndefined, HashKeyCheckHoleyFloat64NotHoleOrUndefined>: new(p1: in_place_t, f: Ptr<HashKeyCheckHoleyFloat64NotHoleOrUndefined>) -> Self = Self::new_in_place_t_hash_eq_hash_82);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckHomomorphicMap, HashKeyCheckHomomorphicMap>: new(p1: in_place_t, f: Ptr<HashKeyCheckHomomorphicMap>) -> Self = Self::new_in_place_t_hash_eq_hash_83);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckInstanceType, HashKeyCheckInstanceType>: new(p1: in_place_t, f: Ptr<HashKeyCheckInstanceType>) -> Self = Self::new_in_place_t_hash_eq_hash_84);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckInt32Condition, HashKeyCheckInt32Condition>: new(p1: in_place_t, f: Ptr<HashKeyCheckInt32Condition>) -> Self = Self::new_in_place_t_hash_eq_hash_85);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckInt32IsSmi, HashKeyCheckInt32IsSmi>: new(p1: in_place_t, f: Ptr<HashKeyCheckInt32IsSmi>) -> Self = Self::new_in_place_t_hash_eq_hash_86);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckIntPtrIsSmi, HashKeyCheckIntPtrIsSmi>: new(p1: in_place_t, f: Ptr<HashKeyCheckIntPtrIsSmi>) -> Self = Self::new_in_place_t_hash_eq_hash_87);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckJSDataViewBounds, HashKeyCheckJSDataViewBounds>: new(p1: in_place_t, f: Ptr<HashKeyCheckJSDataViewBounds>) -> Self = Self::new_in_place_t_hash_eq_hash_88);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckJSReceiverOrNullOrUndefined, HashKeyCheckJSReceiverOrNullOrUndefined>: new(p1: in_place_t, f: Ptr<HashKeyCheckJSReceiverOrNullOrUndefined>) -> Self = Self::new_in_place_t_hash_eq_hash_89);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckMaglevType, HashKeyCheckMaglevType>: new(p1: in_place_t, f: Ptr<HashKeyCheckMaglevType>) -> Self = Self::new_in_place_t_hash_eq_hash_90);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckMaps, HashKeyCheckMaps>: new(p1: in_place_t, f: Ptr<HashKeyCheckMaps>) -> Self = Self::new_in_place_t_hash_eq_hash_91);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckMapsWithAlreadyLoadedMap, HashKeyCheckMapsWithAlreadyLoadedMap>: new(p1: in_place_t, f: Ptr<HashKeyCheckMapsWithAlreadyLoadedMap>) -> Self = Self::new_in_place_t_hash_eq_hash_92);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckMapsWithMigration, HashKeyCheckMapsWithMigration>: new(p1: in_place_t, f: Ptr<HashKeyCheckMapsWithMigration>) -> Self = Self::new_in_place_t_hash_eq_hash_93);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckMapsWithMigrationAndDeopt, HashKeyCheckMapsWithMigrationAndDeopt>: new(p1: in_place_t, f: Ptr<HashKeyCheckMapsWithMigrationAndDeopt>) -> Self = Self::new_in_place_t_hash_eq_hash_94);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckNotHole, HashKeyCheckNotHole>: new(p1: in_place_t, f: Ptr<HashKeyCheckNotHole>) -> Self = Self::new_in_place_t_hash_eq_hash_95);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckNotUndefined, HashKeyCheckNotUndefined>: new(p1: in_place_t, f: Ptr<HashKeyCheckNotUndefined>) -> Self = Self::new_in_place_t_hash_eq_hash_96);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckNumber, HashKeyCheckNumber>: new(p1: in_place_t, f: Ptr<HashKeyCheckNumber>) -> Self = Self::new_in_place_t_hash_eq_hash_97);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckSmi, HashKeyCheckSmi>: new(p1: in_place_t, f: Ptr<HashKeyCheckSmi>) -> Self = Self::new_in_place_t_hash_eq_hash_98);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckString, HashKeyCheckString>: new(p1: in_place_t, f: Ptr<HashKeyCheckString>) -> Self = Self::new_in_place_t_hash_eq_hash_99);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckStringOrOddball, HashKeyCheckStringOrOddball>: new(p1: in_place_t, f: Ptr<HashKeyCheckStringOrOddball>) -> Self = Self::new_in_place_t_hash_eq_hash_100);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckStringOrStringWrapper, HashKeyCheckStringOrStringWrapper>: new(p1: in_place_t, f: Ptr<HashKeyCheckStringOrStringWrapper>) -> Self = Self::new_in_place_t_hash_eq_hash_101);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckSymbol, HashKeyCheckSymbol>: new(p1: in_place_t, f: Ptr<HashKeyCheckSymbol>) -> Self = Self::new_in_place_t_hash_eq_hash_102);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckTypedArrayBounds, HashKeyCheckTypedArrayBounds>: new(p1: in_place_t, f: Ptr<HashKeyCheckTypedArrayBounds>) -> Self = Self::new_in_place_t_hash_eq_hash_103);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckTypedArrayValid, HashKeyCheckTypedArrayValid>: new(p1: in_place_t, f: Ptr<HashKeyCheckTypedArrayValid>) -> Self = Self::new_in_place_t_hash_eq_hash_104);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckUint32IsSmi, HashKeyCheckUint32IsSmi>: new(p1: in_place_t, f: Ptr<HashKeyCheckUint32IsSmi>) -> Self = Self::new_in_place_t_hash_eq_hash_105);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckValue, HashKeyCheckValue>: new(p1: in_place_t, f: Ptr<HashKeyCheckValue>) -> Self = Self::new_in_place_t_hash_eq_hash_106);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckValueEqualsInt32, HashKeyCheckValueEqualsInt32>: new(p1: in_place_t, f: Ptr<HashKeyCheckValueEqualsInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_107);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckValueEqualsString, HashKeyCheckValueEqualsString>: new(p1: in_place_t, f: Ptr<HashKeyCheckValueEqualsString>) -> Self = Self::new_in_place_t_hash_eq_hash_108);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedFloat64ToInt32, HashKeyCheckedFloat64ToInt32>: new(p1: in_place_t, f: Ptr<HashKeyCheckedFloat64ToInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_109);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedFloat64ToSmiSizedInt32, HashKeyCheckedFloat64ToSmiSizedInt32>: new(p1: in_place_t, f: Ptr<HashKeyCheckedFloat64ToSmiSizedInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_110);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedFloat64ToUint32, HashKeyCheckedFloat64ToUint32>: new(p1: in_place_t, f: Ptr<HashKeyCheckedFloat64ToUint32>) -> Self = Self::new_in_place_t_hash_eq_hash_111);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedHoleyFloat64ToFloat64, HashKeyCheckedHoleyFloat64ToFloat64>: new(p1: in_place_t, f: Ptr<HashKeyCheckedHoleyFloat64ToFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_112);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedHoleyFloat64ToInt32, HashKeyCheckedHoleyFloat64ToInt32>: new(p1: in_place_t, f: Ptr<HashKeyCheckedHoleyFloat64ToInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_113);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedHoleyFloat64ToSmiSizedInt32, HashKeyCheckedHoleyFloat64ToSmiSizedInt32>: new(p1: in_place_t, f: Ptr<HashKeyCheckedHoleyFloat64ToSmiSizedInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_114);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedHoleyFloat64ToUint32, HashKeyCheckedHoleyFloat64ToUint32>: new(p1: in_place_t, f: Ptr<HashKeyCheckedHoleyFloat64ToUint32>) -> Self = Self::new_in_place_t_hash_eq_hash_115);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedInt32ToUint32, HashKeyCheckedInt32ToUint32>: new(p1: in_place_t, f: Ptr<HashKeyCheckedInt32ToUint32>) -> Self = Self::new_in_place_t_hash_eq_hash_116);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedIntPtrToInt32, HashKeyCheckedIntPtrToInt32>: new(p1: in_place_t, f: Ptr<HashKeyCheckedIntPtrToInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_117);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedIntPtrToUint32, HashKeyCheckedIntPtrToUint32>: new(p1: in_place_t, f: Ptr<HashKeyCheckedIntPtrToUint32>) -> Self = Self::new_in_place_t_hash_eq_hash_118);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedInternalizedString, HashKeyCheckedInternalizedString>: new(p1: in_place_t, f: Ptr<HashKeyCheckedInternalizedString>) -> Self = Self::new_in_place_t_hash_eq_hash_119);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedNumberOrOddballToFloat64, HashKeyCheckedNumberOrOddballToFloat64>: new(p1: in_place_t, f: Ptr<HashKeyCheckedNumberOrOddballToFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_120);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedNumberOrOddballToHoleyFloat64, HashKeyCheckedNumberOrOddballToHoleyFloat64>: new(p1: in_place_t, f: Ptr<HashKeyCheckedNumberOrOddballToHoleyFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_121);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedNumberOrOddballToUint8Clamped, HashKeyCheckedNumberOrOddballToUint8Clamped>: new(p1: in_place_t, f: Ptr<HashKeyCheckedNumberOrOddballToUint8Clamped>) -> Self = Self::new_in_place_t_hash_eq_hash_122);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedNumberToFloat64, HashKeyCheckedNumberToFloat64>: new(p1: in_place_t, f: Ptr<HashKeyCheckedNumberToFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_123);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedNumberToInt32, HashKeyCheckedNumberToInt32>: new(p1: in_place_t, f: Ptr<HashKeyCheckedNumberToInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_124);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedObjectToIndex, HashKeyCheckedObjectToIndex>: new(p1: in_place_t, f: Ptr<HashKeyCheckedObjectToIndex>) -> Self = Self::new_in_place_t_hash_eq_hash_125);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedSmiDecrement, HashKeyCheckedSmiDecrement>: new(p1: in_place_t, f: Ptr<HashKeyCheckedSmiDecrement>) -> Self = Self::new_in_place_t_hash_eq_hash_126);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedSmiIncrement, HashKeyCheckedSmiIncrement>: new(p1: in_place_t, f: Ptr<HashKeyCheckedSmiIncrement>) -> Self = Self::new_in_place_t_hash_eq_hash_127);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedSmiSizedInt32, HashKeyCheckedSmiSizedInt32>: new(p1: in_place_t, f: Ptr<HashKeyCheckedSmiSizedInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_128);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedSmiTagFloat64, HashKeyCheckedSmiTagFloat64>: new(p1: in_place_t, f: Ptr<HashKeyCheckedSmiTagFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_129);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedSmiTagHoleyFloat64, HashKeyCheckedSmiTagHoleyFloat64>: new(p1: in_place_t, f: Ptr<HashKeyCheckedSmiTagHoleyFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_130);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedSmiTagInt32, HashKeyCheckedSmiTagInt32>: new(p1: in_place_t, f: Ptr<HashKeyCheckedSmiTagInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_131);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedSmiTagIntPtr, HashKeyCheckedSmiTagIntPtr>: new(p1: in_place_t, f: Ptr<HashKeyCheckedSmiTagIntPtr>) -> Self = Self::new_in_place_t_hash_eq_hash_132);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedSmiTagUint32, HashKeyCheckedSmiTagUint32>: new(p1: in_place_t, f: Ptr<HashKeyCheckedSmiTagUint32>) -> Self = Self::new_in_place_t_hash_eq_hash_133);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedSmiUntag, HashKeyCheckedSmiUntag>: new(p1: in_place_t, f: Ptr<HashKeyCheckedSmiUntag>) -> Self = Self::new_in_place_t_hash_eq_hash_134);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckedUint32ToInt32, HashKeyCheckedUint32ToInt32>: new(p1: in_place_t, f: Ptr<HashKeyCheckedUint32ToInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_135);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCheckpointedJump, HashKeyCheckpointedJump>: new(p1: in_place_t, f: Ptr<HashKeyCheckpointedJump>) -> Self = Self::new_in_place_t_hash_eq_hash_136);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyConsStringMap, HashKeyConsStringMap>: new(p1: in_place_t, f: Ptr<HashKeyConsStringMap>) -> Self = Self::new_in_place_t_hash_eq_hash_137);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyConstantGapMove, HashKeyConstantGapMove>: new(p1: in_place_t, f: Ptr<HashKeyConstantGapMove>) -> Self = Self::new_in_place_t_hash_eq_hash_138);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyConstruct, HashKeyConstruct>: new(p1: in_place_t, f: Ptr<HashKeyConstruct>) -> Self = Self::new_in_place_t_hash_eq_hash_139);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyConstructForwardVarargs, HashKeyConstructForwardVarargs>: new(p1: in_place_t, f: Ptr<HashKeyConstructForwardVarargs>) -> Self = Self::new_in_place_t_hash_eq_hash_140);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyConstructWithSpread, HashKeyConstructWithSpread>: new(p1: in_place_t, f: Ptr<HashKeyConstructWithSpread>) -> Self = Self::new_in_place_t_hash_eq_hash_141);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyConvertHoleToUndefined, HashKeyConvertHoleToUndefined>: new(p1: in_place_t, f: Ptr<HashKeyConvertHoleToUndefined>) -> Self = Self::new_in_place_t_hash_eq_hash_142);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyConvertReceiver, HashKeyConvertReceiver>: new(p1: in_place_t, f: Ptr<HashKeyConvertReceiver>) -> Self = Self::new_in_place_t_hash_eq_hash_143);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCreateArrayLiteral, HashKeyCreateArrayLiteral>: new(p1: in_place_t, f: Ptr<HashKeyCreateArrayLiteral>) -> Self = Self::new_in_place_t_hash_eq_hash_144);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCreateClosure, HashKeyCreateClosure>: new(p1: in_place_t, f: Ptr<HashKeyCreateClosure>) -> Self = Self::new_in_place_t_hash_eq_hash_145);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCreateFastArrayElements, HashKeyCreateFastArrayElements>: new(p1: in_place_t, f: Ptr<HashKeyCreateFastArrayElements>) -> Self = Self::new_in_place_t_hash_eq_hash_146);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCreateFunctionContext, HashKeyCreateFunctionContext>: new(p1: in_place_t, f: Ptr<HashKeyCreateFunctionContext>) -> Self = Self::new_in_place_t_hash_eq_hash_147);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCreateObjectLiteral, HashKeyCreateObjectLiteral>: new(p1: in_place_t, f: Ptr<HashKeyCreateObjectLiteral>) -> Self = Self::new_in_place_t_hash_eq_hash_148);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCreateRegExpLiteral, HashKeyCreateRegExpLiteral>: new(p1: in_place_t, f: Ptr<HashKeyCreateRegExpLiteral>) -> Self = Self::new_in_place_t_hash_eq_hash_149);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCreateShallowArrayLiteral, HashKeyCreateShallowArrayLiteral>: new(p1: in_place_t, f: Ptr<HashKeyCreateShallowArrayLiteral>) -> Self = Self::new_in_place_t_hash_eq_hash_150);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCreateShallowObjectLiteral, HashKeyCreateShallowObjectLiteral>: new(p1: in_place_t, f: Ptr<HashKeyCreateShallowObjectLiteral>) -> Self = Self::new_in_place_t_hash_eq_hash_151);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyDead, HashKeyDead>: new(p1: in_place_t, f: Ptr<HashKeyDead>) -> Self = Self::new_in_place_t_hash_eq_hash_152);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyDeadValue, HashKeyDeadValue>: new(p1: in_place_t, f: Ptr<HashKeyDeadValue>) -> Self = Self::new_in_place_t_hash_eq_hash_153);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyDebugBreak, HashKeyDebugBreak>: new(p1: in_place_t, f: Ptr<HashKeyDebugBreak>) -> Self = Self::new_in_place_t_hash_eq_hash_154);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyDefineKeyedOwnGeneric, HashKeyDefineKeyedOwnGeneric>: new(p1: in_place_t, f: Ptr<HashKeyDefineKeyedOwnGeneric>) -> Self = Self::new_in_place_t_hash_eq_hash_155);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyDefineNamedOwnGeneric, HashKeyDefineNamedOwnGeneric>: new(p1: in_place_t, f: Ptr<HashKeyDefineNamedOwnGeneric>) -> Self = Self::new_in_place_t_hash_eq_hash_156);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyDeleteProperty, HashKeyDeleteProperty>: new(p1: in_place_t, f: Ptr<HashKeyDeleteProperty>) -> Self = Self::new_in_place_t_hash_eq_hash_157);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyDeopt, HashKeyDeopt>: new(p1: in_place_t, f: Ptr<HashKeyDeopt>) -> Self = Self::new_in_place_t_hash_eq_hash_158);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyEnsureWritableFastElements, HashKeyEnsureWritableFastElements>: new(p1: in_place_t, f: Ptr<HashKeyEnsureWritableFastElements>) -> Self = Self::new_in_place_t_hash_eq_hash_159);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyExtendPropertiesBackingStore, HashKeyExtendPropertiesBackingStore>: new(p1: in_place_t, f: Ptr<HashKeyExtendPropertiesBackingStore>) -> Self = Self::new_in_place_t_hash_eq_hash_160);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFastCreateClosure, HashKeyFastCreateClosure>: new(p1: in_place_t, f: Ptr<HashKeyFastCreateClosure>) -> Self = Self::new_in_place_t_hash_eq_hash_161);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64Abs, HashKeyFloat64Abs>: new(p1: in_place_t, f: Ptr<HashKeyFloat64Abs>) -> Self = Self::new_in_place_t_hash_eq_hash_162);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64Add, HashKeyFloat64Add>: new(p1: in_place_t, f: Ptr<HashKeyFloat64Add>) -> Self = Self::new_in_place_t_hash_eq_hash_163);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64Compare, HashKeyFloat64Compare>: new(p1: in_place_t, f: Ptr<HashKeyFloat64Compare>) -> Self = Self::new_in_place_t_hash_eq_hash_164);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64Constant, HashKeyFloat64Constant>: new(p1: in_place_t, f: Ptr<HashKeyFloat64Constant>) -> Self = Self::new_in_place_t_hash_eq_hash_165);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64CountLeadingZeros, HashKeyFloat64CountLeadingZeros>: new(p1: in_place_t, f: Ptr<HashKeyFloat64CountLeadingZeros>) -> Self = Self::new_in_place_t_hash_eq_hash_166);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64Divide, HashKeyFloat64Divide>: new(p1: in_place_t, f: Ptr<HashKeyFloat64Divide>) -> Self = Self::new_in_place_t_hash_eq_hash_167);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64Exponentiate, HashKeyFloat64Exponentiate>: new(p1: in_place_t, f: Ptr<HashKeyFloat64Exponentiate>) -> Self = Self::new_in_place_t_hash_eq_hash_168);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64Ieee754Binary, HashKeyFloat64Ieee754Binary>: new(p1: in_place_t, f: Ptr<HashKeyFloat64Ieee754Binary>) -> Self = Self::new_in_place_t_hash_eq_hash_169);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64Ieee754Unary, HashKeyFloat64Ieee754Unary>: new(p1: in_place_t, f: Ptr<HashKeyFloat64Ieee754Unary>) -> Self = Self::new_in_place_t_hash_eq_hash_170);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64Max, HashKeyFloat64Max>: new(p1: in_place_t, f: Ptr<HashKeyFloat64Max>) -> Self = Self::new_in_place_t_hash_eq_hash_171);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64Min, HashKeyFloat64Min>: new(p1: in_place_t, f: Ptr<HashKeyFloat64Min>) -> Self = Self::new_in_place_t_hash_eq_hash_172);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64Modulus, HashKeyFloat64Modulus>: new(p1: in_place_t, f: Ptr<HashKeyFloat64Modulus>) -> Self = Self::new_in_place_t_hash_eq_hash_173);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64Multiply, HashKeyFloat64Multiply>: new(p1: in_place_t, f: Ptr<HashKeyFloat64Multiply>) -> Self = Self::new_in_place_t_hash_eq_hash_174);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64Negate, HashKeyFloat64Negate>: new(p1: in_place_t, f: Ptr<HashKeyFloat64Negate>) -> Self = Self::new_in_place_t_hash_eq_hash_175);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64Round, HashKeyFloat64Round>: new(p1: in_place_t, f: Ptr<HashKeyFloat64Round>) -> Self = Self::new_in_place_t_hash_eq_hash_176);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64RoundToFloat32, HashKeyFloat64RoundToFloat32>: new(p1: in_place_t, f: Ptr<HashKeyFloat64RoundToFloat32>) -> Self = Self::new_in_place_t_hash_eq_hash_177);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64SameValue, HashKeyFloat64SameValue>: new(p1: in_place_t, f: Ptr<HashKeyFloat64SameValue>) -> Self = Self::new_in_place_t_hash_eq_hash_178);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64SpeculateSafeAdd, HashKeyFloat64SpeculateSafeAdd>: new(p1: in_place_t, f: Ptr<HashKeyFloat64SpeculateSafeAdd>) -> Self = Self::new_in_place_t_hash_eq_hash_179);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64Sqrt, HashKeyFloat64Sqrt>: new(p1: in_place_t, f: Ptr<HashKeyFloat64Sqrt>) -> Self = Self::new_in_place_t_hash_eq_hash_180);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64Subtract, HashKeyFloat64Subtract>: new(p1: in_place_t, f: Ptr<HashKeyFloat64Subtract>) -> Self = Self::new_in_place_t_hash_eq_hash_181);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64ToBoolean, HashKeyFloat64ToBoolean>: new(p1: in_place_t, f: Ptr<HashKeyFloat64ToBoolean>) -> Self = Self::new_in_place_t_hash_eq_hash_182);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64ToSilencedFloat64, HashKeyFloat64ToSilencedFloat64>: new(p1: in_place_t, f: Ptr<HashKeyFloat64ToSilencedFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_183);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64ToString, HashKeyFloat64ToString>: new(p1: in_place_t, f: Ptr<HashKeyFloat64ToString>) -> Self = Self::new_in_place_t_hash_eq_hash_184);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64ToTagged, HashKeyFloat64ToTagged>: new(p1: in_place_t, f: Ptr<HashKeyFloat64ToTagged>) -> Self = Self::new_in_place_t_hash_eq_hash_185);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFloat64ToUint8Clamped, HashKeyFloat64ToUint8Clamped>: new(p1: in_place_t, f: Ptr<HashKeyFloat64ToUint8Clamped>) -> Self = Self::new_in_place_t_hash_eq_hash_186);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyForInNext, HashKeyForInNext>: new(p1: in_place_t, f: Ptr<HashKeyForInNext>) -> Self = Self::new_in_place_t_hash_eq_hash_187);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyForInPrepare, HashKeyForInPrepare>: new(p1: in_place_t, f: Ptr<HashKeyForInPrepare>) -> Self = Self::new_in_place_t_hash_eq_hash_188);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFulfillPromise, HashKeyFulfillPromise>: new(p1: in_place_t, f: Ptr<HashKeyFulfillPromise>) -> Self = Self::new_in_place_t_hash_eq_hash_189);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFunctionEntryStackCheck, HashKeyFunctionEntryStackCheck>: new(p1: in_place_t, f: Ptr<HashKeyFunctionEntryStackCheck>) -> Self = Self::new_in_place_t_hash_eq_hash_190);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGapMove, HashKeyGapMove>: new(p1: in_place_t, f: Ptr<HashKeyGapMove>) -> Self = Self::new_in_place_t_hash_eq_hash_191);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGeneratorRestoreRegister, HashKeyGeneratorRestoreRegister>: new(p1: in_place_t, f: Ptr<HashKeyGeneratorRestoreRegister>) -> Self = Self::new_in_place_t_hash_eq_hash_192);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGeneratorStore, HashKeyGeneratorStore>: new(p1: in_place_t, f: Ptr<HashKeyGeneratorStore>) -> Self = Self::new_in_place_t_hash_eq_hash_193);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericAdd, HashKeyGenericAdd>: new(p1: in_place_t, f: Ptr<HashKeyGenericAdd>) -> Self = Self::new_in_place_t_hash_eq_hash_194);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericBitwiseAnd, HashKeyGenericBitwiseAnd>: new(p1: in_place_t, f: Ptr<HashKeyGenericBitwiseAnd>) -> Self = Self::new_in_place_t_hash_eq_hash_195);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericBitwiseNot, HashKeyGenericBitwiseNot>: new(p1: in_place_t, f: Ptr<HashKeyGenericBitwiseNot>) -> Self = Self::new_in_place_t_hash_eq_hash_196);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericBitwiseOr, HashKeyGenericBitwiseOr>: new(p1: in_place_t, f: Ptr<HashKeyGenericBitwiseOr>) -> Self = Self::new_in_place_t_hash_eq_hash_197);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericBitwiseXor, HashKeyGenericBitwiseXor>: new(p1: in_place_t, f: Ptr<HashKeyGenericBitwiseXor>) -> Self = Self::new_in_place_t_hash_eq_hash_198);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericDecrement, HashKeyGenericDecrement>: new(p1: in_place_t, f: Ptr<HashKeyGenericDecrement>) -> Self = Self::new_in_place_t_hash_eq_hash_199);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericDivide, HashKeyGenericDivide>: new(p1: in_place_t, f: Ptr<HashKeyGenericDivide>) -> Self = Self::new_in_place_t_hash_eq_hash_200);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericEqual, HashKeyGenericEqual>: new(p1: in_place_t, f: Ptr<HashKeyGenericEqual>) -> Self = Self::new_in_place_t_hash_eq_hash_201);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericExponentiate, HashKeyGenericExponentiate>: new(p1: in_place_t, f: Ptr<HashKeyGenericExponentiate>) -> Self = Self::new_in_place_t_hash_eq_hash_202);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericGreaterThan, HashKeyGenericGreaterThan>: new(p1: in_place_t, f: Ptr<HashKeyGenericGreaterThan>) -> Self = Self::new_in_place_t_hash_eq_hash_203);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericGreaterThanOrEqual, HashKeyGenericGreaterThanOrEqual>: new(p1: in_place_t, f: Ptr<HashKeyGenericGreaterThanOrEqual>) -> Self = Self::new_in_place_t_hash_eq_hash_204);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericIncrement, HashKeyGenericIncrement>: new(p1: in_place_t, f: Ptr<HashKeyGenericIncrement>) -> Self = Self::new_in_place_t_hash_eq_hash_205);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericLessThan, HashKeyGenericLessThan>: new(p1: in_place_t, f: Ptr<HashKeyGenericLessThan>) -> Self = Self::new_in_place_t_hash_eq_hash_206);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericLessThanOrEqual, HashKeyGenericLessThanOrEqual>: new(p1: in_place_t, f: Ptr<HashKeyGenericLessThanOrEqual>) -> Self = Self::new_in_place_t_hash_eq_hash_207);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericModulus, HashKeyGenericModulus>: new(p1: in_place_t, f: Ptr<HashKeyGenericModulus>) -> Self = Self::new_in_place_t_hash_eq_hash_208);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericMultiply, HashKeyGenericMultiply>: new(p1: in_place_t, f: Ptr<HashKeyGenericMultiply>) -> Self = Self::new_in_place_t_hash_eq_hash_209);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericNegate, HashKeyGenericNegate>: new(p1: in_place_t, f: Ptr<HashKeyGenericNegate>) -> Self = Self::new_in_place_t_hash_eq_hash_210);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericShiftLeft, HashKeyGenericShiftLeft>: new(p1: in_place_t, f: Ptr<HashKeyGenericShiftLeft>) -> Self = Self::new_in_place_t_hash_eq_hash_211);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericShiftRight, HashKeyGenericShiftRight>: new(p1: in_place_t, f: Ptr<HashKeyGenericShiftRight>) -> Self = Self::new_in_place_t_hash_eq_hash_212);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericShiftRightLogical, HashKeyGenericShiftRightLogical>: new(p1: in_place_t, f: Ptr<HashKeyGenericShiftRightLogical>) -> Self = Self::new_in_place_t_hash_eq_hash_213);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericStrictEqual, HashKeyGenericStrictEqual>: new(p1: in_place_t, f: Ptr<HashKeyGenericStrictEqual>) -> Self = Self::new_in_place_t_hash_eq_hash_214);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGenericSubtract, HashKeyGenericSubtract>: new(p1: in_place_t, f: Ptr<HashKeyGenericSubtract>) -> Self = Self::new_in_place_t_hash_eq_hash_215);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGetContinuationPreservedEmbedderData, HashKeyGetContinuationPreservedEmbedderData>: new(p1: in_place_t, f: Ptr<HashKeyGetContinuationPreservedEmbedderData>) -> Self = Self::new_in_place_t_hash_eq_hash_216);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGetIterator, HashKeyGetIterator>: new(p1: in_place_t, f: Ptr<HashKeyGetIterator>) -> Self = Self::new_in_place_t_hash_eq_hash_217);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGetKeyedGeneric, HashKeyGetKeyedGeneric>: new(p1: in_place_t, f: Ptr<HashKeyGetKeyedGeneric>) -> Self = Self::new_in_place_t_hash_eq_hash_218);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGetSecondReturnedValue, HashKeyGetSecondReturnedValue>: new(p1: in_place_t, f: Ptr<HashKeyGetSecondReturnedValue>) -> Self = Self::new_in_place_t_hash_eq_hash_219);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyGetTemplateObject, HashKeyGetTemplateObject>: new(p1: in_place_t, f: Ptr<HashKeyGetTemplateObject>) -> Self = Self::new_in_place_t_hash_eq_hash_220);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyHandleNoHeapWritesInterrupt, HashKeyHandleNoHeapWritesInterrupt>: new(p1: in_place_t, f: Ptr<HashKeyHandleNoHeapWritesInterrupt>) -> Self = Self::new_in_place_t_hash_eq_hash_221);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyHasInPrototypeChain, HashKeyHasInPrototypeChain>: new(p1: in_place_t, f: Ptr<HashKeyHasInPrototypeChain>) -> Self = Self::new_in_place_t_hash_eq_hash_222);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyHeapConstant, HashKeyHeapConstant>: new(p1: in_place_t, f: Ptr<HashKeyHeapConstant>) -> Self = Self::new_in_place_t_hash_eq_hash_223);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyHoleyFloat64Constant, HashKeyHoleyFloat64Constant>: new(p1: in_place_t, f: Ptr<HashKeyHoleyFloat64Constant>) -> Self = Self::new_in_place_t_hash_eq_hash_224);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyHoleyFloat64IsUndefinedOrHole, HashKeyHoleyFloat64IsUndefinedOrHole>: new(p1: in_place_t, f: Ptr<HashKeyHoleyFloat64IsUndefinedOrHole>) -> Self = Self::new_in_place_t_hash_eq_hash_225);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyHoleyFloat64ToTagged, HashKeyHoleyFloat64ToTagged>: new(p1: in_place_t, f: Ptr<HashKeyHoleyFloat64ToTagged>) -> Self = Self::new_in_place_t_hash_eq_hash_226);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyIdentity, HashKeyIdentity>: new(p1: in_place_t, f: Ptr<HashKeyIdentity>) -> Self = Self::new_in_place_t_hash_eq_hash_227);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInitialValue, HashKeyInitialValue>: new(p1: in_place_t, f: Ptr<HashKeyInitialValue>) -> Self = Self::new_in_place_t_hash_eq_hash_228);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32AbsWithOverflow, HashKeyInt32AbsWithOverflow>: new(p1: in_place_t, f: Ptr<HashKeyInt32AbsWithOverflow>) -> Self = Self::new_in_place_t_hash_eq_hash_229);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32Add, HashKeyInt32Add>: new(p1: in_place_t, f: Ptr<HashKeyInt32Add>) -> Self = Self::new_in_place_t_hash_eq_hash_230);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32AddWithOverflow, HashKeyInt32AddWithOverflow>: new(p1: in_place_t, f: Ptr<HashKeyInt32AddWithOverflow>) -> Self = Self::new_in_place_t_hash_eq_hash_231);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32BitwiseAnd, HashKeyInt32BitwiseAnd>: new(p1: in_place_t, f: Ptr<HashKeyInt32BitwiseAnd>) -> Self = Self::new_in_place_t_hash_eq_hash_232);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32BitwiseNot, HashKeyInt32BitwiseNot>: new(p1: in_place_t, f: Ptr<HashKeyInt32BitwiseNot>) -> Self = Self::new_in_place_t_hash_eq_hash_233);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32BitwiseOr, HashKeyInt32BitwiseOr>: new(p1: in_place_t, f: Ptr<HashKeyInt32BitwiseOr>) -> Self = Self::new_in_place_t_hash_eq_hash_234);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32BitwiseXor, HashKeyInt32BitwiseXor>: new(p1: in_place_t, f: Ptr<HashKeyInt32BitwiseXor>) -> Self = Self::new_in_place_t_hash_eq_hash_235);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32Compare, HashKeyInt32Compare>: new(p1: in_place_t, f: Ptr<HashKeyInt32Compare>) -> Self = Self::new_in_place_t_hash_eq_hash_236);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32Constant, HashKeyInt32Constant>: new(p1: in_place_t, f: Ptr<HashKeyInt32Constant>) -> Self = Self::new_in_place_t_hash_eq_hash_237);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32CountLeadingZeros, HashKeyInt32CountLeadingZeros>: new(p1: in_place_t, f: Ptr<HashKeyInt32CountLeadingZeros>) -> Self = Self::new_in_place_t_hash_eq_hash_238);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32Decrement, HashKeyInt32Decrement>: new(p1: in_place_t, f: Ptr<HashKeyInt32Decrement>) -> Self = Self::new_in_place_t_hash_eq_hash_239);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32DecrementWithOverflow, HashKeyInt32DecrementWithOverflow>: new(p1: in_place_t, f: Ptr<HashKeyInt32DecrementWithOverflow>) -> Self = Self::new_in_place_t_hash_eq_hash_240);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32Divide, HashKeyInt32Divide>: new(p1: in_place_t, f: Ptr<HashKeyInt32Divide>) -> Self = Self::new_in_place_t_hash_eq_hash_241);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32DivideWithOverflow, HashKeyInt32DivideWithOverflow>: new(p1: in_place_t, f: Ptr<HashKeyInt32DivideWithOverflow>) -> Self = Self::new_in_place_t_hash_eq_hash_242);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32Increment, HashKeyInt32Increment>: new(p1: in_place_t, f: Ptr<HashKeyInt32Increment>) -> Self = Self::new_in_place_t_hash_eq_hash_243);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32IncrementWithOverflow, HashKeyInt32IncrementWithOverflow>: new(p1: in_place_t, f: Ptr<HashKeyInt32IncrementWithOverflow>) -> Self = Self::new_in_place_t_hash_eq_hash_244);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32ModulusWithOverflow, HashKeyInt32ModulusWithOverflow>: new(p1: in_place_t, f: Ptr<HashKeyInt32ModulusWithOverflow>) -> Self = Self::new_in_place_t_hash_eq_hash_245);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32Multiply, HashKeyInt32Multiply>: new(p1: in_place_t, f: Ptr<HashKeyInt32Multiply>) -> Self = Self::new_in_place_t_hash_eq_hash_246);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32MultiplyOverflownBits, HashKeyInt32MultiplyOverflownBits>: new(p1: in_place_t, f: Ptr<HashKeyInt32MultiplyOverflownBits>) -> Self = Self::new_in_place_t_hash_eq_hash_247);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32MultiplyWithOverflow, HashKeyInt32MultiplyWithOverflow>: new(p1: in_place_t, f: Ptr<HashKeyInt32MultiplyWithOverflow>) -> Self = Self::new_in_place_t_hash_eq_hash_248);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32NegateWithOverflow, HashKeyInt32NegateWithOverflow>: new(p1: in_place_t, f: Ptr<HashKeyInt32NegateWithOverflow>) -> Self = Self::new_in_place_t_hash_eq_hash_249);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32ShiftLeft, HashKeyInt32ShiftLeft>: new(p1: in_place_t, f: Ptr<HashKeyInt32ShiftLeft>) -> Self = Self::new_in_place_t_hash_eq_hash_250);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32ShiftRight, HashKeyInt32ShiftRight>: new(p1: in_place_t, f: Ptr<HashKeyInt32ShiftRight>) -> Self = Self::new_in_place_t_hash_eq_hash_251);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32ShiftRightLogical, HashKeyInt32ShiftRightLogical>: new(p1: in_place_t, f: Ptr<HashKeyInt32ShiftRightLogical>) -> Self = Self::new_in_place_t_hash_eq_hash_252);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32Subtract, HashKeyInt32Subtract>: new(p1: in_place_t, f: Ptr<HashKeyInt32Subtract>) -> Self = Self::new_in_place_t_hash_eq_hash_253);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32SubtractWithOverflow, HashKeyInt32SubtractWithOverflow>: new(p1: in_place_t, f: Ptr<HashKeyInt32SubtractWithOverflow>) -> Self = Self::new_in_place_t_hash_eq_hash_254);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32ToBoolean, HashKeyInt32ToBoolean>: new(p1: in_place_t, f: Ptr<HashKeyInt32ToBoolean>) -> Self = Self::new_in_place_t_hash_eq_hash_255);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32ToNumber, HashKeyInt32ToNumber>: new(p1: in_place_t, f: Ptr<HashKeyInt32ToNumber>) -> Self = Self::new_in_place_t_hash_eq_hash_256);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32ToString, HashKeyInt32ToString>: new(p1: in_place_t, f: Ptr<HashKeyInt32ToString>) -> Self = Self::new_in_place_t_hash_eq_hash_257);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyInt32ToUint8Clamped, HashKeyInt32ToUint8Clamped>: new(p1: in_place_t, f: Ptr<HashKeyInt32ToUint8Clamped>) -> Self = Self::new_in_place_t_hash_eq_hash_258);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyIntPtrConstant, HashKeyIntPtrConstant>: new(p1: in_place_t, f: Ptr<HashKeyIntPtrConstant>) -> Self = Self::new_in_place_t_hash_eq_hash_259);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyIntPtrToBoolean, HashKeyIntPtrToBoolean>: new(p1: in_place_t, f: Ptr<HashKeyIntPtrToBoolean>) -> Self = Self::new_in_place_t_hash_eq_hash_260);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyIntPtrToNumber, HashKeyIntPtrToNumber>: new(p1: in_place_t, f: Ptr<HashKeyIntPtrToNumber>) -> Self = Self::new_in_place_t_hash_eq_hash_261);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyJump, HashKeyJump>: new(p1: in_place_t, f: Ptr<HashKeyJump>) -> Self = Self::new_in_place_t_hash_eq_hash_262);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyJumpLoop, HashKeyJumpLoop>: new(p1: in_place_t, f: Ptr<HashKeyJumpLoop>) -> Self = Self::new_in_place_t_hash_eq_hash_263);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadContextSlot, HashKeyLoadContextSlot>: new(p1: in_place_t, f: Ptr<HashKeyLoadContextSlot>) -> Self = Self::new_in_place_t_hash_eq_hash_264);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadContextSlotNoCells, HashKeyLoadContextSlotNoCells>: new(p1: in_place_t, f: Ptr<HashKeyLoadContextSlotNoCells>) -> Self = Self::new_in_place_t_hash_eq_hash_265);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadDataViewByteLength, HashKeyLoadDataViewByteLength>: new(p1: in_place_t, f: Ptr<HashKeyLoadDataViewByteLength>) -> Self = Self::new_in_place_t_hash_eq_hash_266);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadDataViewDataPointer, HashKeyLoadDataViewDataPointer>: new(p1: in_place_t, f: Ptr<HashKeyLoadDataViewDataPointer>) -> Self = Self::new_in_place_t_hash_eq_hash_267);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadDictionaryField, HashKeyLoadDictionaryField>: new(p1: in_place_t, f: Ptr<HashKeyLoadDictionaryField>) -> Self = Self::new_in_place_t_hash_eq_hash_268);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadDoubleConstantTypedArrayElement, HashKeyLoadDoubleConstantTypedArrayElement>: new(p1: in_place_t, f: Ptr<HashKeyLoadDoubleConstantTypedArrayElement>) -> Self = Self::new_in_place_t_hash_eq_hash_269);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadDoubleDataViewElement, HashKeyLoadDoubleDataViewElement>: new(p1: in_place_t, f: Ptr<HashKeyLoadDoubleDataViewElement>) -> Self = Self::new_in_place_t_hash_eq_hash_270);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadDoubleTypedArrayElement, HashKeyLoadDoubleTypedArrayElement>: new(p1: in_place_t, f: Ptr<HashKeyLoadDoubleTypedArrayElement>) -> Self = Self::new_in_place_t_hash_eq_hash_271);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadEnumCacheLength, HashKeyLoadEnumCacheLength>: new(p1: in_place_t, f: Ptr<HashKeyLoadEnumCacheLength>) -> Self = Self::new_in_place_t_hash_eq_hash_272);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadFixedArrayElement, HashKeyLoadFixedArrayElement>: new(p1: in_place_t, f: Ptr<HashKeyLoadFixedArrayElement>) -> Self = Self::new_in_place_t_hash_eq_hash_273);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadFixedDoubleArrayElement, HashKeyLoadFixedDoubleArrayElement>: new(p1: in_place_t, f: Ptr<HashKeyLoadFixedDoubleArrayElement>) -> Self = Self::new_in_place_t_hash_eq_hash_274);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadFloat64, HashKeyLoadFloat64>: new(p1: in_place_t, f: Ptr<HashKeyLoadFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_275);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadGlobal, HashKeyLoadGlobal>: new(p1: in_place_t, f: Ptr<HashKeyLoadGlobal>) -> Self = Self::new_in_place_t_hash_eq_hash_276);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadHoleyFixedDoubleArrayElement, HashKeyLoadHoleyFixedDoubleArrayElement>: new(p1: in_place_t, f: Ptr<HashKeyLoadHoleyFixedDoubleArrayElement>) -> Self = Self::new_in_place_t_hash_eq_hash_277);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadInt32, HashKeyLoadInt32>: new(p1: in_place_t, f: Ptr<HashKeyLoadInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_278);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadInt32DataViewElement, HashKeyLoadInt32DataViewElement>: new(p1: in_place_t, f: Ptr<HashKeyLoadInt32DataViewElement>) -> Self = Self::new_in_place_t_hash_eq_hash_279);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadNamedFromSuperGeneric, HashKeyLoadNamedFromSuperGeneric>: new(p1: in_place_t, f: Ptr<HashKeyLoadNamedFromSuperGeneric>) -> Self = Self::new_in_place_t_hash_eq_hash_280);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadNamedGeneric, HashKeyLoadNamedGeneric>: new(p1: in_place_t, f: Ptr<HashKeyLoadNamedGeneric>) -> Self = Self::new_in_place_t_hash_eq_hash_281);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadSignedIntConstantTypedArrayElement, HashKeyLoadSignedIntConstantTypedArrayElement>: new(p1: in_place_t, f: Ptr<HashKeyLoadSignedIntConstantTypedArrayElement>) -> Self = Self::new_in_place_t_hash_eq_hash_282);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadSignedIntTypedArrayElement, HashKeyLoadSignedIntTypedArrayElement>: new(p1: in_place_t, f: Ptr<HashKeyLoadSignedIntTypedArrayElement>) -> Self = Self::new_in_place_t_hash_eq_hash_283);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadTaggedField_2, HashKeyLoadTaggedField_2>: new(p1: in_place_t, f: Ptr<HashKeyLoadTaggedField_2>) -> Self = Self::new_in_place_t_hash_eq_hash_284);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadTaggedFieldByFieldIndex, HashKeyLoadTaggedFieldByFieldIndex>: new(p1: in_place_t, f: Ptr<HashKeyLoadTaggedFieldByFieldIndex>) -> Self = Self::new_in_place_t_hash_eq_hash_285);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadTypedArrayLength, HashKeyLoadTypedArrayLength>: new(p1: in_place_t, f: Ptr<HashKeyLoadTypedArrayLength>) -> Self = Self::new_in_place_t_hash_eq_hash_286);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadUint32DataViewElement, HashKeyLoadUint32DataViewElement>: new(p1: in_place_t, f: Ptr<HashKeyLoadUint32DataViewElement>) -> Self = Self::new_in_place_t_hash_eq_hash_287);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadUnsignedIntConstantTypedArrayElement, HashKeyLoadUnsignedIntConstantTypedArrayElement>: new(p1: in_place_t, f: Ptr<HashKeyLoadUnsignedIntConstantTypedArrayElement>) -> Self = Self::new_in_place_t_hash_eq_hash_288);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLoadUnsignedIntTypedArrayElement, HashKeyLoadUnsignedIntTypedArrayElement>: new(p1: in_place_t, f: Ptr<HashKeyLoadUnsignedIntTypedArrayElement>) -> Self = Self::new_in_place_t_hash_eq_hash_289);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyLogicalNot, HashKeyLogicalNot>: new(p1: in_place_t, f: Ptr<HashKeyLogicalNot>) -> Self = Self::new_in_place_t_hash_eq_hash_290);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyMajorGCForCompilerTesting, HashKeyMajorGCForCompilerTesting>: new(p1: in_place_t, f: Ptr<HashKeyMajorGCForCompilerTesting>) -> Self = Self::new_in_place_t_hash_eq_hash_291);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyMapPrototypeGet, HashKeyMapPrototypeGet>: new(p1: in_place_t, f: Ptr<HashKeyMapPrototypeGet>) -> Self = Self::new_in_place_t_hash_eq_hash_292);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyMapPrototypeGetInt32Key, HashKeyMapPrototypeGetInt32Key>: new(p1: in_place_t, f: Ptr<HashKeyMapPrototypeGetInt32Key>) -> Self = Self::new_in_place_t_hash_eq_hash_293);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyMaybeGrowFastElements, HashKeyMaybeGrowFastElements>: new(p1: in_place_t, f: Ptr<HashKeyMaybeGrowFastElements>) -> Self = Self::new_in_place_t_hash_eq_hash_294);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyMigrateMapIfNeeded, HashKeyMigrateMapIfNeeded>: new(p1: in_place_t, f: Ptr<HashKeyMigrateMapIfNeeded>) -> Self = Self::new_in_place_t_hash_eq_hash_295);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyNewConsString, HashKeyNewConsString>: new(p1: in_place_t, f: Ptr<HashKeyNewConsString>) -> Self = Self::new_in_place_t_hash_eq_hash_296);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyNumberToString, HashKeyNumberToString>: new(p1: in_place_t, f: Ptr<HashKeyNumberToString>) -> Self = Self::new_in_place_t_hash_eq_hash_297);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyObjectIsArray, HashKeyObjectIsArray>: new(p1: in_place_t, f: Ptr<HashKeyObjectIsArray>) -> Self = Self::new_in_place_t_hash_eq_hash_298);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyProcessWasmArgument, HashKeyProcessWasmArgument>: new(p1: in_place_t, f: Ptr<HashKeyProcessWasmArgument>) -> Self = Self::new_in_place_t_hash_eq_hash_299);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyReduceInterruptBudgetForLoop, HashKeyReduceInterruptBudgetForLoop>: new(p1: in_place_t, f: Ptr<HashKeyReduceInterruptBudgetForLoop>) -> Self = Self::new_in_place_t_hash_eq_hash_300);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyReduceInterruptBudgetForReturn, HashKeyReduceInterruptBudgetForReturn>: new(p1: in_place_t, f: Ptr<HashKeyReduceInterruptBudgetForReturn>) -> Self = Self::new_in_place_t_hash_eq_hash_301);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyRegisterInput, HashKeyRegisterInput>: new(p1: in_place_t, f: Ptr<HashKeyRegisterInput>) -> Self = Self::new_in_place_t_hash_eq_hash_302);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyRestLength, HashKeyRestLength>: new(p1: in_place_t, f: Ptr<HashKeyRestLength>) -> Self = Self::new_in_place_t_hash_eq_hash_303);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyRetain, HashKeyRetain>: new(p1: in_place_t, f: Ptr<HashKeyRetain>) -> Self = Self::new_in_place_t_hash_eq_hash_304);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyReturn, HashKeyReturn>: new(p1: in_place_t, f: Ptr<HashKeyReturn>) -> Self = Self::new_in_place_t_hash_eq_hash_305);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyReturnedValue, HashKeyReturnedValue>: new(p1: in_place_t, f: Ptr<HashKeyReturnedValue>) -> Self = Self::new_in_place_t_hash_eq_hash_306);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyRootConstant, HashKeyRootConstant>: new(p1: in_place_t, f: Ptr<HashKeyRootConstant>) -> Self = Self::new_in_place_t_hash_eq_hash_307);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeySetContinuationPreservedEmbedderData, HashKeySetContinuationPreservedEmbedderData>: new(p1: in_place_t, f: Ptr<HashKeySetContinuationPreservedEmbedderData>) -> Self = Self::new_in_place_t_hash_eq_hash_308);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeySetKeyedGeneric, HashKeySetKeyedGeneric>: new(p1: in_place_t, f: Ptr<HashKeySetKeyedGeneric>) -> Self = Self::new_in_place_t_hash_eq_hash_309);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeySetNamedGeneric, HashKeySetNamedGeneric>: new(p1: in_place_t, f: Ptr<HashKeySetNamedGeneric>) -> Self = Self::new_in_place_t_hash_eq_hash_310);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeySetPendingMessage, HashKeySetPendingMessage>: new(p1: in_place_t, f: Ptr<HashKeySetPendingMessage>) -> Self = Self::new_in_place_t_hash_eq_hash_311);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeySetPrototypeHas, HashKeySetPrototypeHas>: new(p1: in_place_t, f: Ptr<HashKeySetPrototypeHas>) -> Self = Self::new_in_place_t_hash_eq_hash_312);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeySmiConstant, HashKeySmiConstant>: new(p1: in_place_t, f: Ptr<HashKeySmiConstant>) -> Self = Self::new_in_place_t_hash_eq_hash_313);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeySmiToString, HashKeySmiToString>: new(p1: in_place_t, f: Ptr<HashKeySmiToString>) -> Self = Self::new_in_place_t_hash_eq_hash_314);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreContextSlotWithWriteBarrier, HashKeyStoreContextSlotWithWriteBarrier>: new(p1: in_place_t, f: Ptr<HashKeyStoreContextSlotWithWriteBarrier>) -> Self = Self::new_in_place_t_hash_eq_hash_315);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreDoubleConstantTypedArrayElement, HashKeyStoreDoubleConstantTypedArrayElement>: new(p1: in_place_t, f: Ptr<HashKeyStoreDoubleConstantTypedArrayElement>) -> Self = Self::new_in_place_t_hash_eq_hash_316);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreDoubleDataViewElement, HashKeyStoreDoubleDataViewElement>: new(p1: in_place_t, f: Ptr<HashKeyStoreDoubleDataViewElement>) -> Self = Self::new_in_place_t_hash_eq_hash_317);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreDoubleTypedArrayElement, HashKeyStoreDoubleTypedArrayElement>: new(p1: in_place_t, f: Ptr<HashKeyStoreDoubleTypedArrayElement>) -> Self = Self::new_in_place_t_hash_eq_hash_318);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreFixedArrayElementNoWriteBarrier, HashKeyStoreFixedArrayElementNoWriteBarrier>: new(p1: in_place_t, f: Ptr<HashKeyStoreFixedArrayElementNoWriteBarrier>) -> Self = Self::new_in_place_t_hash_eq_hash_319);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreFixedArrayElementWithWriteBarrier, HashKeyStoreFixedArrayElementWithWriteBarrier>: new(p1: in_place_t, f: Ptr<HashKeyStoreFixedArrayElementWithWriteBarrier>) -> Self = Self::new_in_place_t_hash_eq_hash_320);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreFixedDoubleArrayElement, HashKeyStoreFixedDoubleArrayElement>: new(p1: in_place_t, f: Ptr<HashKeyStoreFixedDoubleArrayElement>) -> Self = Self::new_in_place_t_hash_eq_hash_321);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreFixedDoubleArrayHole, HashKeyStoreFixedDoubleArrayHole>: new(p1: in_place_t, f: Ptr<HashKeyStoreFixedDoubleArrayHole>) -> Self = Self::new_in_place_t_hash_eq_hash_322);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreFixedHoleyDoubleArrayElement, HashKeyStoreFixedHoleyDoubleArrayElement>: new(p1: in_place_t, f: Ptr<HashKeyStoreFixedHoleyDoubleArrayElement>) -> Self = Self::new_in_place_t_hash_eq_hash_323);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreFloat64, HashKeyStoreFloat64>: new(p1: in_place_t, f: Ptr<HashKeyStoreFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_324);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreFloat64ContextCell, HashKeyStoreFloat64ContextCell>: new(p1: in_place_t, f: Ptr<HashKeyStoreFloat64ContextCell>) -> Self = Self::new_in_place_t_hash_eq_hash_325);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreGlobal, HashKeyStoreGlobal>: new(p1: in_place_t, f: Ptr<HashKeyStoreGlobal>) -> Self = Self::new_in_place_t_hash_eq_hash_326);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreInArrayLiteralGeneric, HashKeyStoreInArrayLiteralGeneric>: new(p1: in_place_t, f: Ptr<HashKeyStoreInArrayLiteralGeneric>) -> Self = Self::new_in_place_t_hash_eq_hash_327);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreInt32, HashKeyStoreInt32>: new(p1: in_place_t, f: Ptr<HashKeyStoreInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_328);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreInt32ContextCell, HashKeyStoreInt32ContextCell>: new(p1: in_place_t, f: Ptr<HashKeyStoreInt32ContextCell>) -> Self = Self::new_in_place_t_hash_eq_hash_329);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreInt32DataViewElement, HashKeyStoreInt32DataViewElement>: new(p1: in_place_t, f: Ptr<HashKeyStoreInt32DataViewElement>) -> Self = Self::new_in_place_t_hash_eq_hash_330);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreIntConstantTypedArrayElement, HashKeyStoreIntConstantTypedArrayElement>: new(p1: in_place_t, f: Ptr<HashKeyStoreIntConstantTypedArrayElement>) -> Self = Self::new_in_place_t_hash_eq_hash_331);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreIntTypedArrayElement, HashKeyStoreIntTypedArrayElement>: new(p1: in_place_t, f: Ptr<HashKeyStoreIntTypedArrayElement>) -> Self = Self::new_in_place_t_hash_eq_hash_332);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreMap, HashKeyStoreMap>: new(p1: in_place_t, f: Ptr<HashKeyStoreMap>) -> Self = Self::new_in_place_t_hash_eq_hash_333);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreSmiContextCell, HashKeyStoreSmiContextCell>: new(p1: in_place_t, f: Ptr<HashKeyStoreSmiContextCell>) -> Self = Self::new_in_place_t_hash_eq_hash_334);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreTaggedFieldNoWriteBarrier, HashKeyStoreTaggedFieldNoWriteBarrier>: new(p1: in_place_t, f: Ptr<HashKeyStoreTaggedFieldNoWriteBarrier>) -> Self = Self::new_in_place_t_hash_eq_hash_335);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreTaggedFieldWithWriteBarrier, HashKeyStoreTaggedFieldWithWriteBarrier>: new(p1: in_place_t, f: Ptr<HashKeyStoreTaggedFieldWithWriteBarrier>) -> Self = Self::new_in_place_t_hash_eq_hash_336);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStoreTrustedPointerFieldWithWriteBarrier, HashKeyStoreTrustedPointerFieldWithWriteBarrier>: new(p1: in_place_t, f: Ptr<HashKeyStoreTrustedPointerFieldWithWriteBarrier>) -> Self = Self::new_in_place_t_hash_eq_hash_337);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStringAt, HashKeyStringAt>: new(p1: in_place_t, f: Ptr<HashKeyStringAt>) -> Self = Self::new_in_place_t_hash_eq_hash_338);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStringConcat, HashKeyStringConcat>: new(p1: in_place_t, f: Ptr<HashKeyStringConcat>) -> Self = Self::new_in_place_t_hash_eq_hash_339);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStringEqual, HashKeyStringEqual>: new(p1: in_place_t, f: Ptr<HashKeyStringEqual>) -> Self = Self::new_in_place_t_hash_eq_hash_340);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStringIndexOf, HashKeyStringIndexOf>: new(p1: in_place_t, f: Ptr<HashKeyStringIndexOf>) -> Self = Self::new_in_place_t_hash_eq_hash_341);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStringLength, HashKeyStringLength>: new(p1: in_place_t, f: Ptr<HashKeyStringLength>) -> Self = Self::new_in_place_t_hash_eq_hash_342);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStringLocaleCompareIntl, HashKeyStringLocaleCompareIntl>: new(p1: in_place_t, f: Ptr<HashKeyStringLocaleCompareIntl>) -> Self = Self::new_in_place_t_hash_eq_hash_343);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStringSlice, HashKeyStringSlice>: new(p1: in_place_t, f: Ptr<HashKeyStringSlice>) -> Self = Self::new_in_place_t_hash_eq_hash_344);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStringSubstring, HashKeyStringSubstring>: new(p1: in_place_t, f: Ptr<HashKeyStringSubstring>) -> Self = Self::new_in_place_t_hash_eq_hash_345);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeySwitch, HashKeySwitch>: new(p1: in_place_t, f: Ptr<HashKeySwitch>) -> Self = Self::new_in_place_t_hash_eq_hash_346);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTaggedCountLeadingZeros, HashKeyTaggedCountLeadingZeros>: new(p1: in_place_t, f: Ptr<HashKeyTaggedCountLeadingZeros>) -> Self = Self::new_in_place_t_hash_eq_hash_347);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTaggedEqual, HashKeyTaggedEqual>: new(p1: in_place_t, f: Ptr<HashKeyTaggedEqual>) -> Self = Self::new_in_place_t_hash_eq_hash_348);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTaggedIndexConstant, HashKeyTaggedIndexConstant>: new(p1: in_place_t, f: Ptr<HashKeyTaggedIndexConstant>) -> Self = Self::new_in_place_t_hash_eq_hash_349);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTaggedNotEqual, HashKeyTaggedNotEqual>: new(p1: in_place_t, f: Ptr<HashKeyTaggedNotEqual>) -> Self = Self::new_in_place_t_hash_eq_hash_350);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTestInstanceOf, HashKeyTestInstanceOf>: new(p1: in_place_t, f: Ptr<HashKeyTestInstanceOf>) -> Self = Self::new_in_place_t_hash_eq_hash_351);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTestTypeOf, HashKeyTestTypeOf>: new(p1: in_place_t, f: Ptr<HashKeyTestTypeOf>) -> Self = Self::new_in_place_t_hash_eq_hash_352);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTestUndetectable, HashKeyTestUndetectable>: new(p1: in_place_t, f: Ptr<HashKeyTestUndetectable>) -> Self = Self::new_in_place_t_hash_eq_hash_353);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyThrow, HashKeyThrow>: new(p1: in_place_t, f: Ptr<HashKeyThrow>) -> Self = Self::new_in_place_t_hash_eq_hash_354);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyThrowIfNotCallable, HashKeyThrowIfNotCallable>: new(p1: in_place_t, f: Ptr<HashKeyThrowIfNotCallable>) -> Self = Self::new_in_place_t_hash_eq_hash_355);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyThrowIfNotSuperConstructor, HashKeyThrowIfNotSuperConstructor>: new(p1: in_place_t, f: Ptr<HashKeyThrowIfNotSuperConstructor>) -> Self = Self::new_in_place_t_hash_eq_hash_356);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyThrowReferenceErrorIfTdzHole, HashKeyThrowReferenceErrorIfTdzHole>: new(p1: in_place_t, f: Ptr<HashKeyThrowReferenceErrorIfTdzHole>) -> Self = Self::new_in_place_t_hash_eq_hash_357);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyThrowSuperAlreadyCalledIfNotTdzHole, HashKeyThrowSuperAlreadyCalledIfNotTdzHole>: new(p1: in_place_t, f: Ptr<HashKeyThrowSuperAlreadyCalledIfNotTdzHole>) -> Self = Self::new_in_place_t_hash_eq_hash_358);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyThrowSuperNotCalledIfTdzHole, HashKeyThrowSuperNotCalledIfTdzHole>: new(p1: in_place_t, f: Ptr<HashKeyThrowSuperNotCalledIfTdzHole>) -> Self = Self::new_in_place_t_hash_eq_hash_359);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyToBoolean, HashKeyToBoolean>: new(p1: in_place_t, f: Ptr<HashKeyToBoolean>) -> Self = Self::new_in_place_t_hash_eq_hash_360);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyToBooleanLogicalNot, HashKeyToBooleanLogicalNot>: new(p1: in_place_t, f: Ptr<HashKeyToBooleanLogicalNot>) -> Self = Self::new_in_place_t_hash_eq_hash_361);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyToName, HashKeyToName>: new(p1: in_place_t, f: Ptr<HashKeyToName>) -> Self = Self::new_in_place_t_hash_eq_hash_362);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyToNumberOrNumeric, HashKeyToNumberOrNumeric>: new(p1: in_place_t, f: Ptr<HashKeyToNumberOrNumeric>) -> Self = Self::new_in_place_t_hash_eq_hash_363);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyToObject, HashKeyToObject>: new(p1: in_place_t, f: Ptr<HashKeyToObject>) -> Self = Self::new_in_place_t_hash_eq_hash_364);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyToString, HashKeyToString>: new(p1: in_place_t, f: Ptr<HashKeyToString>) -> Self = Self::new_in_place_t_hash_eq_hash_365);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTransitionAndStoreArrayElement, HashKeyTransitionAndStoreArrayElement>: new(p1: in_place_t, f: Ptr<HashKeyTransitionAndStoreArrayElement>) -> Self = Self::new_in_place_t_hash_eq_hash_366);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTransitionElementsKind, HashKeyTransitionElementsKind>: new(p1: in_place_t, f: Ptr<HashKeyTransitionElementsKind>) -> Self = Self::new_in_place_t_hash_eq_hash_367);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTransitionElementsKindOrCheckMap, HashKeyTransitionElementsKindOrCheckMap>: new(p1: in_place_t, f: Ptr<HashKeyTransitionElementsKindOrCheckMap>) -> Self = Self::new_in_place_t_hash_eq_hash_368);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTrap, HashKeyTrap>: new(p1: in_place_t, f: Ptr<HashKeyTrap>) -> Self = Self::new_in_place_t_hash_eq_hash_369);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTruncateCheckedNumberAsSafeIntToInt32, HashKeyTruncateCheckedNumberAsSafeIntToInt32>: new(p1: in_place_t, f: Ptr<HashKeyTruncateCheckedNumberAsSafeIntToInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_370);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTruncateCheckedNumberOrOddballToInt32, HashKeyTruncateCheckedNumberOrOddballToInt32>: new(p1: in_place_t, f: Ptr<HashKeyTruncateCheckedNumberOrOddballToInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_371);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTruncateFloat64AsSafeIntToInt32, HashKeyTruncateFloat64AsSafeIntToInt32>: new(p1: in_place_t, f: Ptr<HashKeyTruncateFloat64AsSafeIntToInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_372);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTruncateFloat64ToInt32, HashKeyTruncateFloat64ToInt32>: new(p1: in_place_t, f: Ptr<HashKeyTruncateFloat64ToInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_373);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTruncateHoleyFloat64AsSafeIntToInt32, HashKeyTruncateHoleyFloat64AsSafeIntToInt32>: new(p1: in_place_t, f: Ptr<HashKeyTruncateHoleyFloat64AsSafeIntToInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_374);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTruncateHoleyFloat64ToInt32, HashKeyTruncateHoleyFloat64ToInt32>: new(p1: in_place_t, f: Ptr<HashKeyTruncateHoleyFloat64ToInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_375);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTruncateUint32ToInt32, HashKeyTruncateUint32ToInt32>: new(p1: in_place_t, f: Ptr<HashKeyTruncateUint32ToInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_376);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTruncateUnsafeNumberAsSafeIntToInt32, HashKeyTruncateUnsafeNumberAsSafeIntToInt32>: new(p1: in_place_t, f: Ptr<HashKeyTruncateUnsafeNumberAsSafeIntToInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_377);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTruncateUnsafeNumberOrOddballToInt32, HashKeyTruncateUnsafeNumberOrOddballToInt32>: new(p1: in_place_t, f: Ptr<HashKeyTruncateUnsafeNumberOrOddballToInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_378);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTrustedConstant, HashKeyTrustedConstant>: new(p1: in_place_t, f: Ptr<HashKeyTrustedConstant>) -> Self = Self::new_in_place_t_hash_eq_hash_379);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyTurbofanStaticAssert, HashKeyTurbofanStaticAssert>: new(p1: in_place_t, f: Ptr<HashKeyTurbofanStaticAssert>) -> Self = Self::new_in_place_t_hash_eq_hash_380);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUint32Constant, HashKeyUint32Constant>: new(p1: in_place_t, f: Ptr<HashKeyUint32Constant>) -> Self = Self::new_in_place_t_hash_eq_hash_381);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUint32ToNumber, HashKeyUint32ToNumber>: new(p1: in_place_t, f: Ptr<HashKeyUint32ToNumber>) -> Self = Self::new_in_place_t_hash_eq_hash_382);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUint32ToUint8Clamped, HashKeyUint32ToUint8Clamped>: new(p1: in_place_t, f: Ptr<HashKeyUint32ToUint8Clamped>) -> Self = Self::new_in_place_t_hash_eq_hash_383);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUnsafeFloat64ToHoleyFloat64, HashKeyUnsafeFloat64ToHoleyFloat64>: new(p1: in_place_t, f: Ptr<HashKeyUnsafeFloat64ToHoleyFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_384);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUnsafeFloat64ToInt32, HashKeyUnsafeFloat64ToInt32>: new(p1: in_place_t, f: Ptr<HashKeyUnsafeFloat64ToInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_385);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUnsafeHoleyFloat64ToFloat64, HashKeyUnsafeHoleyFloat64ToFloat64>: new(p1: in_place_t, f: Ptr<HashKeyUnsafeHoleyFloat64ToFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_386);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUnsafeHoleyFloat64ToInt32, HashKeyUnsafeHoleyFloat64ToInt32>: new(p1: in_place_t, f: Ptr<HashKeyUnsafeHoleyFloat64ToInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_387);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUnsafeInt32ToUint32, HashKeyUnsafeInt32ToUint32>: new(p1: in_place_t, f: Ptr<HashKeyUnsafeInt32ToUint32>) -> Self = Self::new_in_place_t_hash_eq_hash_388);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUnsafeNumberOrOddballToFloat64, HashKeyUnsafeNumberOrOddballToFloat64>: new(p1: in_place_t, f: Ptr<HashKeyUnsafeNumberOrOddballToFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_389);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUnsafeNumberOrOddballToHoleyFloat64, HashKeyUnsafeNumberOrOddballToHoleyFloat64>: new(p1: in_place_t, f: Ptr<HashKeyUnsafeNumberOrOddballToHoleyFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_390);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUnsafeNumberToFloat64, HashKeyUnsafeNumberToFloat64>: new(p1: in_place_t, f: Ptr<HashKeyUnsafeNumberToFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_391);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUnsafeSmiTagFloat64, HashKeyUnsafeSmiTagFloat64>: new(p1: in_place_t, f: Ptr<HashKeyUnsafeSmiTagFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_392);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUnsafeSmiTagHoleyFloat64, HashKeyUnsafeSmiTagHoleyFloat64>: new(p1: in_place_t, f: Ptr<HashKeyUnsafeSmiTagHoleyFloat64>) -> Self = Self::new_in_place_t_hash_eq_hash_393);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUnsafeSmiTagInt32, HashKeyUnsafeSmiTagInt32>: new(p1: in_place_t, f: Ptr<HashKeyUnsafeSmiTagInt32>) -> Self = Self::new_in_place_t_hash_eq_hash_394);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUnsafeSmiTagIntPtr, HashKeyUnsafeSmiTagIntPtr>: new(p1: in_place_t, f: Ptr<HashKeyUnsafeSmiTagIntPtr>) -> Self = Self::new_in_place_t_hash_eq_hash_395);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUnsafeSmiTagUint32, HashKeyUnsafeSmiTagUint32>: new(p1: in_place_t, f: Ptr<HashKeyUnsafeSmiTagUint32>) -> Self = Self::new_in_place_t_hash_eq_hash_396);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUnsafeSmiUntag, HashKeyUnsafeSmiUntag>: new(p1: in_place_t, f: Ptr<HashKeyUnsafeSmiUntag>) -> Self = Self::new_in_place_t_hash_eq_hash_397);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUnwrapStringWrapper, HashKeyUnwrapStringWrapper>: new(p1: in_place_t, f: Ptr<HashKeyUnwrapStringWrapper>) -> Self = Self::new_in_place_t_hash_eq_hash_398);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUpdateJSArrayLength, HashKeyUpdateJSArrayLength>: new(p1: in_place_t, f: Ptr<HashKeyUpdateJSArrayLength>) -> Self = Self::new_in_place_t_hash_eq_hash_399);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyVirtualObject, HashKeyVirtualObject>: new(p1: in_place_t, f: Ptr<HashKeyVirtualObject>) -> Self = Self::new_in_place_t_hash_eq_hash_400);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyWeakMapPrototypeGet, HashKeyWeakMapPrototypeGet>: new(p1: in_place_t, f: Ptr<HashKeyWeakMapPrototypeGet>) -> Self = Self::new_in_place_t_hash_eq_hash_401);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyPhi, HashKeyPhi>: new(p1: in_place_t, f: Ptr<HashKeyPhi>) -> Self = Self::new_in_place_t_hash_eq_hash_402);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyPhi_2, HashKeyPhi_2>: new(p1: in_place_t, f: Ptr<HashKeyPhi_2>) -> Self = Self::new_in_place_t_hash_eq_hash_403);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyValueNode, HashKeyValueNode>: new(p1: in_place_t, f: Ptr<HashKeyValueNode>) -> Self = Self::new_in_place_t_hash_eq_hash_404);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyVirtualObject_2, HashKeyVirtualObject_2>: new(p1: in_place_t, f: Ptr<HashKeyVirtualObject_2>) -> Self = Self::new_in_place_t_hash_eq_hash_405);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKey<StringHash, string_view, true, 0>, HashKey<StringHash, string_view, true, 0>>: new(p1: in_place_t, f: Ptr<HashKey<StringHash, string_view, true, 0>>) -> Self = Self::new_in_place_t_string_hash);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyFastTypeIdType, HashKeyFastTypeIdType>: new(p1: in_place_t, f: Ptr<HashKeyFastTypeIdType>) -> Self = Self::new_in_place_t_fast_type_id_type);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStringDictionaryEntry, HashKeyStringDictionaryEntry>: new(p1: in_place_t, f: Ptr<HashKeyStringDictionaryEntry>) -> Self = Self::new_in_place_t_string_2);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyI32Vector, HashKeyI32Vector>: new(p1: in_place_t, f: Ptr<HashKeyI32Vector>) -> Self = Self::new_in_place_t_i32_vector);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyU8Vector, HashKeyU8Vector>: new(p1: in_place_t, f: Ptr<HashKeyU8Vector>) -> Self = Self::new_in_place_t_u8_vector);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyU16Vector, HashKeyU16Vector>: new(p1: in_place_t, f: Ptr<HashKeyU16Vector>) -> Self = Self::new_in_place_t_u16_vector);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyI32I32, HashKeyI32I32>: new(p1: in_place_t, f: Ptr<HashKeyI32I32>) -> Self = Self::new_in_place_t_i32_hash);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyOpIndexPair, HashKeyOpIndexPair>: new(p1: in_place_t, f: Ptr<HashKeyOpIndexPair>) -> Self = Self::new_in_place_t_op_index_pair);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyPhiPair, HashKeyPhiPair>: new(p1: in_place_t, f: Ptr<HashKeyPhiPair>) -> Self = Self::new_in_place_t_phi);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyValueNodePair, HashKeyValueNodePair>: new(p1: in_place_t, f: Ptr<HashKeyValueNodePair>) -> Self = Self::new_in_place_t_value_node);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyI8, HashKeyI8>: new(p1: in_place_t, f: Ptr<HashKeyI8>) -> Self = Self::new_in_place_t_u8_hash);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyU8, HashKeyU8>: new(p1: in_place_t, f: Ptr<HashKeyU8>) -> Self = Self::new_in_place_t_u8_hash_2);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyI32U32, HashKeyI32U32>: new(p1: in_place_t, f: Ptr<HashKeyI32U32>) -> Self = Self::new_in_place_t_u32);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyU32, HashKeyU32>: new(p1: in_place_t, f: Ptr<HashKeyU32>) -> Self = Self::new_in_place_t_u32_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUsize, HashKeyUsize>: new(p1: in_place_t, f: Ptr<HashKeyUsize>) -> Self = Self::new_in_place_t_usize_hash);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyU16, HashKeyU16>: new(p1: in_place_t, f: Ptr<HashKeyU16>) -> Self = Self::new_in_place_t_u16_hash);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeySnapshotScopeId, HashKeySnapshotScopeId>: new(p1: in_place_t, f: Ptr<HashKeySnapshotScopeId>) -> Self = Self::new_in_place_t_snapshot_scope_id);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyWasmCodePointer, HashKeyWasmCodePointer>: new(p1: in_place_t, f: Ptr<HashKeyWasmCodePointer>) -> Self = Self::new_in_place_t_wasm_code_pointer);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBlockIndex, HashKeyBlockIndex>: new(p1: in_place_t, f: Ptr<HashKeyBlockIndex>) -> Self = Self::new_in_place_t_block_index);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyMemoryAddress, HashKeyMemoryAddress>: new(p1: in_place_t, f: Ptr<HashKeyMemoryAddress>) -> Self = Self::new_in_place_t_memory_address);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyOpIndex, HashKeyOpIndex>: new(p1: in_place_t, f: Ptr<HashKeyOpIndex>) -> Self = Self::new_in_place_t_op_index_hash);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStringV, HashKeyStringV>: new(p1: in_place_t, f: Ptr<HashKeyStringV>) -> Self = Self::new_in_place_t_string);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyNone, HashKeyNone>: new(p1: in_place_t, f: Ptr<HashKeyNone>) -> Self = Self::new_in_place_t_none);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyObjectField, HashKeyObjectField>: new(p1: in_place_t, f: Ptr<HashKeyObjectField>) -> Self = Self::new_in_place_t_object_field);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKey<StateHash, Ptr<DFAState>, false, 8>, HashKey<StateHash, Ptr<DFAState>, false, 8>>: new(p1: in_place_t, f: Ptr<HashKey<StateHash, Ptr<DFAState>, false, 8>>) -> Self = Self::new_in_place_t_state_hash);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKey<PrefilterHash, Ptr<Prefilter>, false, 8>, HashKey<PrefilterHash, Ptr<Prefilter>, false, 8>>: new(p1: in_place_t, f: Ptr<HashKey<PrefilterHash, Ptr<Prefilter>, false, 8>>) -> Self = Self::new_in_place_t_prefilter_hash);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyBasePage, HashKeyBasePage>: new(p1: in_place_t, f: Ptr<HashKeyBasePage>) -> Self = Self::new_in_place_t_base_page);
#[cfg(feature = "torque_base")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyUsizePair, HashKeyUsizePair>: new(p1: in_place_t, f: Ptr<HashKeyUsizePair>) -> Self = Self::new_in_place_t_usize_pair);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKey<HashMutablePage, Ptr<MutablePage>, false, 8>, HashKey<HashMutablePage, Ptr<MutablePage>, false, 8>>: new(p1: in_place_t, f: Ptr<HashKey<HashMutablePage, Ptr<MutablePage>, false, 8>>) -> Self = Self::new_in_place_t_mutable_page);
#[cfg(feature = "torque_base")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyItem, HashKeyItem>: new(p1: in_place_t, f: Ptr<HashKeyItem>) -> Self = Self::new_in_place_t_item);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCppGCManagedBase, HashKeyCppGCManagedBase>: new(p1: in_place_t, f: Ptr<HashKeyCppGCManagedBase>) -> Self = Self::new_in_place_t_object_hasher);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyCppHeapExternalObject, HashKeyCppHeapExternalObject>: new(p1: in_place_t, f: Ptr<HashKeyCppHeapExternalObject>) -> Self = Self::new_in_place_t_object_hasher_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyExternalString, HashKeyExternalString>: new(p1: in_place_t, f: Ptr<HashKeyExternalString>) -> Self = Self::new_in_place_t_object_hasher_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKey<ObjectHasher, TaggedHeapObject, false, 8>, HashKey<ObjectHasher, TaggedHeapObject, false, 8>>: new(p1: in_place_t, f: Ptr<HashKey<ObjectHasher, TaggedHeapObject, false, 8>>) -> Self = Self::new_in_place_t_object_hasher_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyJSObject, HashKeyJSObject>: new(p1: in_place_t, f: Ptr<HashKeyJSObject>) -> Self = Self::new_in_place_t_object_hasher_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize) -> usize> as New<HashKeyStringTagged, HashKeyStringTagged>: new(p1: in_place_t, f: Ptr<HashKeyStringTagged>) -> Self = Self::new_in_place_t_object_hasher_6);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::MappedArguments as u8 }>, Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::MappedArguments as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::MappedArguments as u8 }>>) -> Self = Self::new_in_place_t_build_virtual_arguments_object_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::RestParameter as u8 }>, Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::RestParameter as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::RestParameter as u8 }>>) -> Self = Self::new_in_place_t_build_virtual_arguments_object_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::UnmappedArguments as u8 }>, Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::UnmappedArguments as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::UnmappedArguments as u8 }>>) -> Self = Self::new_in_place_t_build_virtual_arguments_object_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::GreaterThan as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::GreaterThan as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::GreaterThan as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::StrictEqual as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::StrictEqual as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::StrictEqual as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::LessThanOrEqual as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::LessThanOrEqual as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::LessThanOrEqual as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::Equal as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::Equal as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::Equal as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::LessThan as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::LessThan as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::LessThan as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::GreaterThanOrEqual as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::GreaterThanOrEqual as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::GreaterThanOrEqual as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_6);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::Equal as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::Equal as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::Equal as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_7);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::StrictEqual as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::StrictEqual as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::StrictEqual as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_8);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::GreaterThanOrEqual as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::GreaterThanOrEqual as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::GreaterThanOrEqual as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_12);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::GreaterThan as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::GreaterThan as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::GreaterThan as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_11);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::LessThan as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::LessThan as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::LessThan as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_9);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::LessThanOrEqual as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::LessThanOrEqual as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::LessThanOrEqual as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_10);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure, Ptr<MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure>) -> Self = Self::new_in_place_t_try_reduce_type_of_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as New<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure, Ptr<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure>) -> Self = Self::new_in_place_t_try_build_proxy_property_access_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef_3 as New<MaglevGraphBuilderTryReduceArrayForEachClosure_2, Ptr<MaglevGraphBuilderTryReduceArrayForEachClosure_2>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderTryReduceArrayForEachClosure_2>) -> Self = Self::new_in_place_t_try_reduce_array_for_each_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef_3 as New<MaglevGraphBuilderTryReduceArrayMapClosure_2, Ptr<MaglevGraphBuilderTryReduceArrayMapClosure_2>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderTryReduceArrayMapClosure_2>) -> Self = Self::new_in_place_t_try_reduce_array_map_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef_4 as New<MaglevGraphBuilderTryReduceArrayForEachClosure, Ptr<MaglevGraphBuilderTryReduceArrayForEachClosure>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderTryReduceArrayForEachClosure>) -> Self = Self::new_in_place_t_try_reduce_array_for_each_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef_4 as New<MaglevGraphBuilderTryReduceArrayMapClosure, Ptr<MaglevGraphBuilderTryReduceArrayMapClosure>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderTryReduceArrayMapClosure>) -> Self = Self::new_in_place_t_try_reduce_array_map_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::UnmappedArguments as u8 }>, Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::UnmappedArguments as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::UnmappedArguments as u8 }>>) -> Self = Self::new_in_place_t_build_virtual_arguments_object_closure_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::MappedArguments as u8 }>, Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::MappedArguments as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::MappedArguments as u8 }>>) -> Self = Self::new_in_place_t_build_virtual_arguments_object_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::RestParameter as u8 }>, Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::RestParameter as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::RestParameter as u8 }>>) -> Self = Self::new_in_place_t_build_virtual_arguments_object_closure_6);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::UnmappedArguments as u8 }>, Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::UnmappedArguments as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::UnmappedArguments as u8 }>>) -> Self = Self::new_in_place_t_build_virtual_arguments_object_closure_8);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::MappedArguments as u8 }>, Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::MappedArguments as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::MappedArguments as u8 }>>) -> Self = Self::new_in_place_t_build_virtual_arguments_object_closure_7);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::RestParameter as u8 }>, Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::RestParameter as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::RestParameter as u8 }>>) -> Self = Self::new_in_place_t_build_virtual_arguments_object_closure_9);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderTryBuildNewConsStringClosure, Ptr<MaglevGraphBuilderTryBuildNewConsStringClosure>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderTryBuildNewConsStringClosure>) -> Self = Self::new_in_place_t_try_build_new_cons_string_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderTryBuildNewConsStringClosure_2, Ptr<MaglevGraphBuilderTryBuildNewConsStringClosure_2>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderTryBuildNewConsStringClosure_2>) -> Self = Self::new_in_place_t_try_build_new_cons_string_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::Equal as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::Equal as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::Equal as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_13);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::StrictEqual as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::StrictEqual as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::StrictEqual as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_14);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::LessThan as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::LessThan as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::LessThan as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_15);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::GreaterThanOrEqual as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::GreaterThanOrEqual as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::GreaterThanOrEqual as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_18);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::GreaterThan as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::GreaterThan as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::GreaterThan as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_17);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::LessThanOrEqual as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::LessThanOrEqual as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::LessThanOrEqual as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_16);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::GreaterThanOrEqual as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::GreaterThanOrEqual as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::GreaterThanOrEqual as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_24);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::GreaterThan as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::GreaterThan as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::GreaterThan as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_23);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::StrictEqual as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::StrictEqual as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::StrictEqual as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_20);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::LessThanOrEqual as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::LessThanOrEqual as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::LessThanOrEqual as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_22);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::LessThan as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::LessThan as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::LessThan as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_21);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::Equal as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::Equal as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::Equal as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_19);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::StrictEqual as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::StrictEqual as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::StrictEqual as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_26);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::Equal as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::Equal as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::Equal as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_25);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::GreaterThan as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::GreaterThan as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::GreaterThan as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_29);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::LessThan as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::LessThan as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::LessThan as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_27);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::GreaterThanOrEqual as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::GreaterThanOrEqual as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::GreaterThanOrEqual as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_30);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::LessThanOrEqual as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::LessThanOrEqual as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::LessThanOrEqual as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_28);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::GreaterThanOrEqual as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::GreaterThanOrEqual as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::GreaterThanOrEqual as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_36);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::LessThan as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::LessThan as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::LessThan as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_33);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::StrictEqual as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::StrictEqual as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::StrictEqual as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_32);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::GreaterThan as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::GreaterThan as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::GreaterThan as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_35);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::Equal as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::Equal as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::Equal as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_31);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::LessThanOrEqual as u8 }>, Ptr<MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::LessThanOrEqual as u8 }>>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::LessThanOrEqual as u8 }>>) -> Self = Self::new_in_place_t_visit_compare_operation_closure_34);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2, Ptr<MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2>) -> Self = Self::new_in_place_t_try_reduce_type_of_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3, Ptr<MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3>) -> Self = Self::new_in_place_t_try_reduce_type_of_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<TryBuildNamedAccessClosure, Ptr<TryBuildNamedAccessClosure>>: new(p1: in_place_t, f: Ptr<TryBuildNamedAccessClosure>) -> Self = Self::new_in_place_t_try_build_named_access_closure_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<TryBuildElementAccessOnStringClosure, Ptr<TryBuildElementAccessOnStringClosure>>: new(p1: in_place_t, f: Ptr<TryBuildElementAccessOnStringClosure>) -> Self = Self::new_in_place_t_try_build_element_access_on_string_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<TryBuildElementAccessOnTypedArrayClosure, Ptr<TryBuildElementAccessOnTypedArrayClosure>>: new(p1: in_place_t, f: Ptr<TryBuildElementAccessOnTypedArrayClosure>) -> Self = Self::new_in_place_t_try_build_element_access_on_typed_array_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<BuildElementLoadOnJSArrayOrJSObjectClosure, Ptr<BuildElementLoadOnJSArrayOrJSObjectClosure>>: new(p1: in_place_t, f: Ptr<BuildElementLoadOnJSArrayOrJSObjectClosure>) -> Self = Self::new_in_place_t_build_element_load_on_js_array_or_js_object_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2, Ptr<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2>) -> Self = Self::new_in_place_t_try_build_proxy_property_access_closure_6);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3, Ptr<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3>) -> Self = Self::new_in_place_t_try_build_proxy_property_access_closure_9);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<TryWithArrayIterationArgsClosure<MaglevGraphBuilder>, Ptr<TryWithArrayIterationArgsClosure<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<TryWithArrayIterationArgsClosure<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_try_with_array_iteration_args_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<TryWithArrayIterationArgsClosure_2<MaglevGraphOptimizer>, Ptr<TryWithArrayIterationArgsClosure_2<MaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<TryWithArrayIterationArgsClosure_2<MaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_try_with_array_iteration_args_closure_8);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<TryWithArrayIterationArgsClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<TryWithArrayIterationArgsClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<TryWithArrayIterationArgsClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_try_with_array_iteration_args_closure_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<TryWithArrayIterationArgsClosure_2<MaglevGraphBuilder>, Ptr<TryWithArrayIterationArgsClosure_2<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<TryWithArrayIterationArgsClosure_2<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_try_with_array_iteration_args_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_try_reduce_array_prototype_at_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphBuilder>, Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_try_reduce_array_prototype_at_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphOptimizer>, Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_try_reduce_array_prototype_at_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphBuilder>, Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_try_reduce_array_prototype_at_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphBuilder>, Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_try_reduce_array_prototype_at_closure_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_try_reduce_array_prototype_at_closure_6);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_try_reduce_array_prototype_at_closure_8);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphBuilder>, Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_try_reduce_array_prototype_at_closure_7);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_try_reduce_array_prototype_at_closure_10);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphBuilder>, Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_try_reduce_array_prototype_at_closure_9);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_try_reduce_array_prototype_at_closure_12);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphBuilder>, Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_try_reduce_array_prototype_at_closure_11);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildInt32MaxClosure<MaglevGraphOptimizer>, Ptr<MaglevReducerBuildInt32MaxClosure<MaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildInt32MaxClosure<MaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_build_int32_max_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildInt32MaxClosure<MaglevGraphBuilder>, Ptr<MaglevReducerBuildInt32MaxClosure<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildInt32MaxClosure<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_build_int32_max_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildInt32MaxClosure_2<MaglevGraphBuilder>, Ptr<MaglevReducerBuildInt32MaxClosure_2<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildInt32MaxClosure_2<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_build_int32_max_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildInt32MaxClosure_2<MaglevGraphOptimizer>, Ptr<MaglevReducerBuildInt32MaxClosure_2<MaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildInt32MaxClosure_2<MaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_build_int32_max_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildInt32MinClosure<MaglevGraphOptimizer>, Ptr<MaglevReducerBuildInt32MinClosure<MaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildInt32MinClosure<MaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_build_int32_min_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildInt32MinClosure<MaglevGraphBuilder>, Ptr<MaglevReducerBuildInt32MinClosure<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildInt32MinClosure<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_build_int32_min_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildInt32MinClosure_2<MaglevGraphBuilder>, Ptr<MaglevReducerBuildInt32MinClosure_2<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildInt32MinClosure_2<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_build_int32_min_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildInt32MinClosure_2<MaglevGraphOptimizer>, Ptr<MaglevReducerBuildInt32MinClosure_2<MaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildInt32MinClosure_2<MaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_build_int32_min_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildInt32SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<MaglevReducerBuildInt32SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildInt32SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_build_int32_sign_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildInt32SignClosure_3<MaglevGraphBuilder>, Ptr<MaglevReducerBuildInt32SignClosure_3<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildInt32SignClosure_3<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_build_int32_sign_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildInt32SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<MaglevReducerBuildInt32SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildInt32SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_build_int32_sign_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildInt32SignClosure_4<MaglevGraphBuilder>, Ptr<MaglevReducerBuildInt32SignClosure_4<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildInt32SignClosure_4<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_build_int32_sign_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildInt32SignClosure<MaglevGraphBuilder>, Ptr<MaglevReducerBuildInt32SignClosure<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildInt32SignClosure<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_build_int32_sign_closure_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildInt32SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<MaglevReducerBuildInt32SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildInt32SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_build_int32_sign_closure_6);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildInt32SignClosure_2<MaglevGraphBuilder>, Ptr<MaglevReducerBuildInt32SignClosure_2<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildInt32SignClosure_2<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_build_int32_sign_closure_7);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildInt32SignClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<MaglevReducerBuildInt32SignClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildInt32SignClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_build_int32_sign_closure_8);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildFloat64SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<MaglevReducerBuildFloat64SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildFloat64SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_build_float64_sign_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildFloat64SignClosure_3<MaglevGraphBuilder>, Ptr<MaglevReducerBuildFloat64SignClosure_3<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildFloat64SignClosure_3<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_build_float64_sign_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildFloat64SignClosure_4<MaglevGraphBuilder>, Ptr<MaglevReducerBuildFloat64SignClosure_4<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildFloat64SignClosure_4<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_build_float64_sign_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildFloat64SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<MaglevReducerBuildFloat64SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildFloat64SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_build_float64_sign_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildFloat64SignClosure<MaglevGraphBuilder>, Ptr<MaglevReducerBuildFloat64SignClosure<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildFloat64SignClosure<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_build_float64_sign_closure_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildFloat64SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<MaglevReducerBuildFloat64SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildFloat64SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_build_float64_sign_closure_6);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildFloat64SignClosure_2<MaglevGraphBuilder>, Ptr<MaglevReducerBuildFloat64SignClosure_2<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildFloat64SignClosure_2<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_build_float64_sign_closure_7);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerBuildFloat64SignClosure_2<MaglevGraphOptimizer>, Ptr<MaglevReducerBuildFloat64SignClosure_2<MaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerBuildFloat64SignClosure_2<MaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_build_float64_sign_closure_8);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_try_reduce_string_prototype_char_at_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphBuilder>, Ptr<MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_try_reduce_string_prototype_char_at_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_try_reduce_string_prototype_char_at_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphBuilder>, Ptr<MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_try_reduce_string_prototype_char_at_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_try_reduce_string_prototype_char_code_at_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<MaglevGraphBuilder>, Ptr<MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_try_reduce_string_prototype_char_code_at_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_try_reduce_string_prototype_char_code_at_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<MaglevGraphBuilder>, Ptr<MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_try_reduce_string_prototype_char_code_at_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceStringPrototypeCodePointAtClosure<MaglevGraphBuilder>, Ptr<MaglevReducerTryReduceStringPrototypeCodePointAtClosure<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceStringPrototypeCodePointAtClosure<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_try_reduce_string_prototype_code_point_at_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceStringPrototypeCodePointAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<MaglevReducerTryReduceStringPrototypeCodePointAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceStringPrototypeCodePointAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_try_reduce_string_prototype_code_point_at_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<MaglevGraphBuilder>, Ptr<MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_try_reduce_string_prototype_code_point_at_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_try_reduce_string_prototype_code_point_at_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_try_reduce_string_prototype_slice_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphBuilder>, Ptr<MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_try_reduce_string_prototype_slice_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphBuilder>, Ptr<MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphBuilder>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphBuilder>>) -> Self = Self::new_in_place_t_try_reduce_string_prototype_slice_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>, Ptr<MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>>: new(p1: in_place_t, f: Ptr<MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>) -> Self = Self::new_in_place_t_try_reduce_string_prototype_slice_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderClosure, Ptr<MaglevGraphBuilderClosure>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderClosure>) -> Self = Self::new_in_place_t_maglev_graph_builder_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize) -> ReduceResult> as New<MaglevGraphBuilderClosure_2, Ptr<MaglevGraphBuilderClosure_2>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderClosure_2>) -> Self = Self::new_in_place_t_maglev_graph_builder_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut ValueNode) -> ReduceResult> as New<MaglevGraphBuilderTryReduceArrayMapClosure_3, Ptr<MaglevGraphBuilderTryReduceArrayMapClosure_3>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderTryReduceArrayMapClosure_3>) -> Self = Self::new_in_place_t_try_reduce_array_map_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult> as New<MaglevGraphBuilderTryReduceArrayMapClosure_4, Ptr<MaglevGraphBuilderTryReduceArrayMapClosure_4>>: new(p1: in_place_t, f: Ptr<MaglevGraphBuilderTryReduceArrayMapClosure_4>) -> Self = Self::new_in_place_t_try_reduce_array_map_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteBackgroundThreadWhileParkedClosure<ParseOnBackgroundClosure>, ExecuteBackgroundThreadWhileParkedClosure<ParseOnBackgroundClosure>>: new(p1: in_place_t, f: Ptr<ExecuteBackgroundThreadWhileParkedClosure<ParseOnBackgroundClosure>>) -> Self = Self::new_in_place_t_execute_background_thread_while_parked_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteBackgroundThreadWhileParkedClosure<ExecuteJobImplClosure>, ExecuteBackgroundThreadWhileParkedClosure<ExecuteJobImplClosure>>: new(p1: in_place_t, f: Ptr<ExecuteBackgroundThreadWhileParkedClosure<ExecuteJobImplClosure>>) -> Self = Self::new_in_place_t_execute_background_thread_while_parked_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteWhileParkedClosure<PersistentHandlesThreadRunClosure>, ExecuteWhileParkedClosure<PersistentHandlesThreadRunClosure>>: new(p1: in_place_t, f: Ptr<ExecuteWhileParkedClosure<PersistentHandlesThreadRunClosure>>) -> Self = Self::new_in_place_t_execute_while_parked_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteWhileParkedClosure<RuntimeWaitUntilBlockedImplClosure>, ExecuteWhileParkedClosure<RuntimeWaitUntilBlockedImplClosure>>: new(p1: in_place_t, f: Ptr<ExecuteWhileParkedClosure<RuntimeWaitUntilBlockedImplClosure>>) -> Self = Self::new_in_place_t_execute_while_parked_closure_13);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorTrustedToSharedTrustedPointerOnClient>>, ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorTrustedToSharedTrustedPointerOnClient>>>: new(p1: in_place_t, f: Ptr<ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorTrustedToSharedTrustedPointerOnClient>>>) -> Self = Self::new_in_place_t_execute_while_parked_closure_17);
#[cfg(feature = "cctest")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteWhileParkedClosure<StartThreadForTaskAndJoinClosure>, ExecuteWhileParkedClosure<StartThreadForTaskAndJoinClosure>>: new(p1: in_place_t, f: Ptr<ExecuteWhileParkedClosure<StartThreadForTaskAndJoinClosure>>) -> Self = Self::new_in_place_t_execute_while_parked_closure_14);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorIdentityMapOnClientThread>>, ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorIdentityMapOnClientThread>>>: new(p1: in_place_t, f: Ptr<ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorIdentityMapOnClientThread>>>) -> Self = Self::new_in_place_t_execute_while_parked_closure_16);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteWhileParkedClosure<LockMutexClosure>, ExecuteWhileParkedClosure<LockMutexClosure>>: new(p1: in_place_t, f: Ptr<ExecuteWhileParkedClosure<LockMutexClosure>>) -> Self = Self::new_in_place_t_execute_while_parked_closure_3);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteWhileParkedClosure<ParkedJoinClosure>, ExecuteWhileParkedClosure<ParkedJoinClosure>>: new(p1: in_place_t, f: Ptr<ExecuteWhileParkedClosure<ParkedJoinClosure>>) -> Self = Self::new_in_place_t_execute_while_parked_closure_7);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorInfiniteLooperThread>>, ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorInfiniteLooperThread>>>: new(p1: in_place_t, f: Ptr<ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorInfiniteLooperThread>>>) -> Self = Self::new_in_place_t_execute_while_parked_closure_15);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteWhileParkedClosure<ParkedMutexGuardIfClosure>, ExecuteWhileParkedClosure<ParkedMutexGuardIfClosure>>: new(p1: in_place_t, f: Ptr<ExecuteWhileParkedClosure<ParkedMutexGuardIfClosure>>) -> Self = Self::new_in_place_t_execute_while_parked_closure_6);
#[cfg(feature = "testing")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteWhileParkedClosure<GetNextClosure>, ExecuteWhileParkedClosure<GetNextClosure>>: new(p1: in_place_t, f: Ptr<ExecuteWhileParkedClosure<GetNextClosure>>) -> Self = Self::new_in_place_t_execute_while_parked_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteWhileParkedClosure<AwaitCollectionBackgroundClosure>, ExecuteWhileParkedClosure<AwaitCollectionBackgroundClosure>>: new(p1: in_place_t, f: Ptr<ExecuteWhileParkedClosure<AwaitCollectionBackgroundClosure>>) -> Self = Self::new_in_place_t_execute_while_parked_closure_12);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteWhileParkedClosure<ConcurrentBlackAllocationThreadRunClosure>, ExecuteWhileParkedClosure<ConcurrentBlackAllocationThreadRunClosure>>: new(p1: in_place_t, f: Ptr<ExecuteWhileParkedClosure<ConcurrentBlackAllocationThreadRunClosure>>) -> Self = Self::new_in_place_t_execute_while_parked_closure_8);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteWhileParkedClosure<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>, ExecuteWhileParkedClosure<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>>: new(p1: in_place_t, f: Ptr<ExecuteWhileParkedClosure<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>>) -> Self = Self::new_in_place_t_execute_while_parked_closure_11);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteWhileParkedClosure<LocalHandlesThreadRunClosure>, ExecuteWhileParkedClosure<LocalHandlesThreadRunClosure>>: new(p1: in_place_t, f: Ptr<ExecuteWhileParkedClosure<LocalHandlesThreadRunClosure>>) -> Self = Self::new_in_place_t_execute_while_parked_closure_4);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteWhileParkedClosure<ParkedWaitClosure>, ExecuteWhileParkedClosure<ParkedWaitClosure>>: new(p1: in_place_t, f: Ptr<ExecuteWhileParkedClosure<ParkedWaitClosure>>) -> Self = Self::new_in_place_t_execute_while_parked_closure_9);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteWhileParkedClosure<EnterGlobalSafepointScopeClosure>, ExecuteWhileParkedClosure<EnterGlobalSafepointScopeClosure>>: new(p1: in_place_t, f: Ptr<ExecuteWhileParkedClosure<EnterGlobalSafepointScopeClosure>>) -> Self = Self::new_in_place_t_execute_while_parked_closure_10);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteWhileParkedClosure<ParkedMutexGuardClosure>, ExecuteWhileParkedClosure<ParkedMutexGuardClosure>>: new(p1: in_place_t, f: Ptr<ExecuteWhileParkedClosure<ParkedMutexGuardClosure>>) -> Self = Self::new_in_place_t_execute_while_parked_closure_5);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<WaitUntilCompilationJobsDoneClosure>, ExecuteMainThreadWhileParkedClosure<WaitUntilCompilationJobsDoneClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<WaitUntilCompilationJobsDoneClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_8);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2>, ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_24);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithRawPointer>>, ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithRawPointer>>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithRawPointer>>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_12);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_14);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<AwaitCompileJobsClosure>, ExecuteMainThreadWhileParkedClosure<AwaitCompileJobsClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<AwaitCompileJobsClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_3);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_9);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_5);
#[cfg(feature = "shell")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure>, ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_17);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_13);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<DeinitClosure>, ExecuteMainThreadWhileParkedClosure<DeinitClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<DeinitClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_2);
#[cfg(feature = "shell")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<QuitOnceClosure>, ExecuteMainThreadWhileParkedClosure<QuitOnceClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<QuitOnceClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_4);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_16);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<SerializeDeserializeAndVerifyForTestingClosure>, ExecuteMainThreadWhileParkedClosure<SerializeDeserializeAndVerifyForTestingClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<SerializeDeserializeAndVerifyForTestingClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_22);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_20);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<IsolateParkOnDisposeWrapperClosure>, ExecuteMainThreadWhileParkedClosure<IsolateParkOnDisposeWrapperClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<IsolateParkOnDisposeWrapperClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_6);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithHandle>>, ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithHandle>>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithHandle>>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_10);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_15);
#[cfg(feature = "shell")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<JoinAllWorkerAndIsolateThreadsClosure>, ExecuteMainThreadWhileParkedClosure<JoinAllWorkerAndIsolateThreadsClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<JoinAllWorkerAndIsolateThreadsClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_7);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_23);
#[cfg(feature = "shell")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<WaitForAllWorkerAndIsolateThreadsClosure>, ExecuteMainThreadWhileParkedClosure<WaitForAllWorkerAndIsolateThreadsClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<WaitForAllWorkerAndIsolateThreadsClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_11);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_21);
#[cfg(feature = "shell")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<MainClosure>, ExecuteMainThreadWhileParkedClosure<MainClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<MainClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_18);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_26);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_19);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure>, ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure>>: new(p1: in_place_t, f: Ptr<ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure>>) -> Self = Self::new_in_place_t_execute_main_thread_while_parked_closure_25);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize)> as New<SleepInSafepointClosure, SleepInSafepointClosure>: new(p1: in_place_t, f: Ptr<SleepInSafepointClosure>) -> Self = Self::new_in_place_t_sleep_in_safepoint_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef_5 as New<InvokeMockClosure, Ptr<InvokeMockClosure>>: new(p1: in_place_t, f: Ptr<InvokeMockClosure>) -> Self = Self::new_in_place_t_invoke_mock_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl_2, ElementOfImpl<ValueType>>, AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl_2, ElementOfImpl<ValueType>>>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl_2, ElementOfImpl<ValueType>>>) -> Self = Self::new_in_place_t_print_corpus_value_closure_6);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosureSimd128DomainDomain, AggregatePrinterPrintCorpusValueClosureSimd128DomainDomain>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosureSimd128DomainDomain>) -> Self = Self::new_in_place_t_print_corpus_value_closure_8);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosureI32InRangeImplI32, AggregatePrinterPrintCorpusValueClosureI32InRangeImplI32>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosureI32InRangeImplI32>) -> Self = Self::new_in_place_t_print_corpus_value_closure_15);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosureSimd128, AggregatePrinterPrintCorpusValueClosureSimd128>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosureSimd128>) -> Self = Self::new_in_place_t_print_corpus_value_closure_4);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosure<AggregateOfImplI32Vector, SequenceContainerOfImplI32, InRangeImpl<i32>>, AggregatePrinterPrintCorpusValueClosure<AggregateOfImplI32Vector, SequenceContainerOfImplI32, InRangeImpl<i32>>>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosure<AggregateOfImplI32Vector, SequenceContainerOfImplI32, InRangeImpl<i32>>>) -> Self = Self::new_in_place_t_print_corpus_value_closure_7);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosureFuzzExtMulPairwiseTree, AggregatePrinterPrintCorpusValueClosureFuzzExtMulPairwiseTree>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosureFuzzExtMulPairwiseTree>) -> Self = Self::new_in_place_t_print_corpus_value_closure_19);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplYes, AggregateOfImplConstructorOfClosure>, AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplYes, AggregateOfImplConstructorOfClosure>>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplYes, AggregateOfImplConstructorOfClosure>>) -> Self = Self::new_in_place_t_print_corpus_value_closure_28);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosureSimd128DomainArray, AggregatePrinterPrintCorpusValueClosureSimd128DomainArray>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosureSimd128DomainArray>) -> Self = Self::new_in_place_t_print_corpus_value_closure_5);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplFieldType, SequenceContainerOfImplFieldType>, AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplFieldType, SequenceContainerOfImplFieldType>>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplFieldType, SequenceContainerOfImplFieldType>>) -> Self = Self::new_in_place_t_print_corpus_value_closure_29);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosureWasmOpcode, AggregatePrinterPrintCorpusValueClosureWasmOpcode>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosureWasmOpcode>) -> Self = Self::new_in_place_t_print_corpus_value_closure_20);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode, AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode>) -> Self = Self::new_in_place_t_print_corpus_value_closure_24);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosureU8SequenceContainerOfImpl, AggregatePrinterPrintCorpusValueClosureU8SequenceContainerOfImpl>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosureU8SequenceContainerOfImpl>) -> Self = Self::new_in_place_t_print_corpus_value_closure_10);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosureU8Domain, AggregatePrinterPrintCorpusValueClosureU8Domain>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosureU8Domain>) -> Self = Self::new_in_place_t_print_corpus_value_closure_21);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModuleGraphSpec, AggregateOfImplDriverActionSpec>, AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModuleGraphSpec, AggregateOfImplDriverActionSpec>>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModuleGraphSpec, AggregateOfImplDriverActionSpec>>) -> Self = Self::new_in_place_t_print_corpus_value_closure_30);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosureU16, AggregatePrinterPrintCorpusValueClosureU16>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosureU16>) -> Self = Self::new_in_place_t_print_corpus_value_closure_22);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosure<AggregateOfImplStringValue, ArbitraryImplString, Domain<Value>>, AggregatePrinterPrintCorpusValueClosure<AggregateOfImplStringValue, ArbitraryImplString, Domain<Value>>>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosure<AggregateOfImplStringValue, ArbitraryImplString, Domain<Value>>>) -> Self = Self::new_in_place_t_print_corpus_value_closure_14);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModule, SequenceContainerOfImplModule>, AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModule, SequenceContainerOfImplModule>>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModule, SequenceContainerOfImplModule>>) -> Self = Self::new_in_place_t_print_corpus_value_closure_18);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplRecursionGroup, SequenceContainerOfImplRecursionGroup>, AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplRecursionGroup, SequenceContainerOfImplRecursionGroup>>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplRecursionGroup, SequenceContainerOfImplRecursionGroup>>) -> Self = Self::new_in_place_t_print_corpus_value_closure_32);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosureFloat32, AggregatePrinterPrintCorpusValueClosureFloat32>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosureFloat32>) -> Self = Self::new_in_place_t_print_corpus_value_closure_17);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosureSimd128Array, AggregatePrinterPrintCorpusValueClosureSimd128Array>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosureSimd128Array>) -> Self = Self::new_in_place_t_print_corpus_value_closure_23);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl, AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl>) -> Self = Self::new_in_place_t_print_corpus_value_closure_25);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplFn, MapImplValue>, AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplFn, MapImplValue>>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplFn, MapImplValue>>) -> Self = Self::new_in_place_t_print_corpus_value_closure_13);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplI32, InRangeImpl<i32>>, AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplI32, InRangeImpl<i32>>>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplI32, InRangeImpl<i32>>>) -> Self = Self::new_in_place_t_print_corpus_value_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplTuple, AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplTuple>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplTuple>) -> Self = Self::new_in_place_t_print_corpus_value_closure_12);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosureU8, AggregatePrinterPrintCorpusValueClosureU8>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosureU8>) -> Self = Self::new_in_place_t_print_corpus_value_closure_11);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosure<AggregateOfImplStringStringSequenceContainerOfImpl, SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplI8InRangeImpl>, AggregatePrinterPrintCorpusValueClosure<AggregateOfImplStringStringSequenceContainerOfImpl, SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplI8InRangeImpl>>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosure<AggregateOfImplStringStringSequenceContainerOfImpl, SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplI8InRangeImpl>>) -> Self = Self::new_in_place_t_print_corpus_value_closure_9);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosure<AggregateOfImplValType, SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplConstructorOfClosureValType>, AggregatePrinterPrintCorpusValueClosure<AggregateOfImplValType, SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplConstructorOfClosureValType>>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosure<AggregateOfImplValType, SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplConstructorOfClosureValType>>) -> Self = Self::new_in_place_t_print_corpus_value_closure_26);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplArray, AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplArray>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplArray>) -> Self = Self::new_in_place_t_print_corpus_value_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplStringStringBasicString, ArbitraryImplString>, AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplStringStringBasicString, ArbitraryImplString>>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplStringStringBasicString, ArbitraryImplString>>) -> Self = Self::new_in_place_t_print_corpus_value_closure_3);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosureConstructorOfClosure, AggregatePrinterPrintCorpusValueClosureConstructorOfClosure>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosureConstructorOfClosure>) -> Self = Self::new_in_place_t_print_corpus_value_closure_31);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosure<AggregateOfImplConstructorOfClosure, OneOfImplConstructorOfClosure, ArbitraryImplBool>, AggregatePrinterPrintCorpusValueClosure<AggregateOfImplConstructorOfClosure, OneOfImplConstructorOfClosure, ArbitraryImplBool>>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosure<AggregateOfImplConstructorOfClosure, OneOfImplConstructorOfClosure, ArbitraryImplBool>>) -> Self = Self::new_in_place_t_print_corpus_value_closure_27);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> as New<AggregatePrinterPrintCorpusValueClosure<AggregateOfImplWasmOpcode, ElementOfImplWasmOpcode, Domain<Float32>>, AggregatePrinterPrintCorpusValueClosure<AggregateOfImplWasmOpcode, ElementOfImplWasmOpcode, Domain<Float32>>>: new(p1: in_place_t, f: Ptr<AggregatePrinterPrintCorpusValueClosure<AggregateOfImplWasmOpcode, ElementOfImplWasmOpcode, Domain<Float32>>>) -> Self = Self::new_in_place_t_print_corpus_value_closure_16);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *const ctrl_t, *mut rt::c_void)> as New<HashtableFreeFunctionsAccessEraseIfClosure, HashtableFreeFunctionsAccessEraseIfClosure>: new(p1: in_place_t, f: Ptr<HashtableFreeFunctionsAccessEraseIfClosure>) -> Self = Self::new_in_place_t_erase_if_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut FuzzTest)> as New<ListRegisteredTestsClosure, ListRegisteredTestsClosure>: new(p1: in_place_t, f: Ptr<ListRegisteredTestsClosure>) -> Self = Self::new_in_place_t_list_registered_tests_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut FuzzTest)> as New<RunSpecifiedFuzzTestClosure, RunSpecifiedFuzzTestClosure>: new(p1: in_place_t, f: Ptr<RunSpecifiedFuzzTestClosure>) -> Self = Self::new_in_place_t_run_specified_fuzz_test_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut FuzzTest)> as New<RegisterFuzzTestsAsGoogleTestsClosure, RegisterFuzzTestsAsGoogleTestsClosure>: new(p1: in_place_t, f: Ptr<RegisterFuzzTestsAsGoogleTestsClosure>) -> Self = Self::new_in_place_t_register_fuzz_tests_as_google_tests_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, string_view, usize, *mut FuzzTestFuzzerImplInput)> as New<TryReadCorpusFromFilesClosure, TryReadCorpusFromFilesClosure>: new(p1: in_place_t, f: Ptr<TryReadCorpusFromFilesClosure>) -> Self = Self::new_in_place_t_try_read_corpus_from_files_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, string_view, usize, *mut FuzzTestFuzzerImplInput)> as New<PopulateFromSeedsClosure, PopulateFromSeedsClosure>: new(p1: in_place_t, f: Ptr<PopulateFromSeedsClosure>) -> Self = Self::new_in_place_t_populate_from_seeds_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, string_view, usize, *mut FuzzTestFuzzerImplInput)> as New<ReadReproducerToMinimizeClosure, ReadReproducerToMinimizeClosure>: new(p1: in_place_t, f: Ptr<ReadReproducerToMinimizeClosure>) -> Self = Self::new_in_place_t_read_reproducer_to_minimize_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, string_view, usize, *mut FuzzTestFuzzerImplInput)> as New<MinimizeCorpusIfInMinimizationModeClosure, MinimizeCorpusIfInMinimizationModeClosure>: new(p1: in_place_t, f: Ptr<MinimizeCorpusIfInMinimizationModeClosure>) -> Self = Self::new_in_place_t_minimize_corpus_if_in_minimization_mode_closure);
#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, string_view, usize, *mut FuzzTestFuzzerImplInput)> as New<__bind_front_t<Ptr<FuzzTestFuzzerImpl>>, Ptr<__bind_front_t<Ptr<FuzzTestFuzzerImpl>>>>: new(p1: in_place_t, f: Ptr<__bind_front_t<Ptr<FuzzTestFuzzerImpl>>>) -> Self = Self::new_in_place_t_member);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize, i32)> as New<WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure, Ptr<WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure>>: new(p1: in_place_t, f: Ptr<WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure>) -> Self = Self::new_in_place_t_build_wasm_stack_entry_wrapper_closure);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize, i32)> as New<WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2, Ptr<WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2>>: new(p1: in_place_t, f: Ptr<WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2>) -> Self = Self::new_in_place_t_build_wasm_stack_entry_wrapper_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize, i32)> as New<GetBufferSizeAndAlignmentForClosure<CanonicalValueType>, Ptr<GetBufferSizeAndAlignmentForClosure<CanonicalValueType>>>: new(p1: in_place_t, f: Ptr<GetBufferSizeAndAlignmentForClosure<CanonicalValueType>>) -> Self = Self::new_in_place_t_get_buffer_size_and_alignment_for_closure_2);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, usize, i32)> as New<GetBufferSizeAndAlignmentForClosure<ValueType>, Ptr<GetBufferSizeAndAlignmentForClosure<ValueType>>>: new(p1: in_place_t, f: Ptr<GetBufferSizeAndAlignmentForClosure<ValueType>>) -> Self = Self::new_in_place_t_get_buffer_size_and_alignment_for_closure);

pub trait New<T, F>: Sized {
    unsafe fn new(p1: in_place_t, f: Ptr<T>) -> Self;
}

#[cfg(feature = "v8")]
impl<T: Copy> Call<ValueNode, T> for FunctionRef<unsafe fn(usize, *mut ValueNode) -> T> {
    #[inline(always)]
    unsafe fn call(&self, args: Ptr<ValueNode>) -> T {
        FunctionRef::<unsafe fn(usize, *mut ValueNode) -> T>::call_value_node(*self, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(FunctionRef<unsafe fn(usize, u32, u32) -> Float32> as CallFloat32<Float32, Float32>: call(self, args: Float32, args_2: Float32) -> Float32 = Self::call_float32);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> as Call<BranchBuilder<MaglevGraphBuilder>, BranchResult>: call(self, args: Ptr<BranchBuilder<MaglevGraphBuilder>>) -> BranchResult = Self::call_branch_builder);
#[cfg(feature = "v8")]
rt::forward!(FunctionRef<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult> as CallFloat32<Ptr<ValueNode>, ReduceResult>: call(self, args: Ptr<ValueNode>, args_2: Ptr<ValueNode>) -> ReduceResult = Self::call_value_node_fn_value_node);
