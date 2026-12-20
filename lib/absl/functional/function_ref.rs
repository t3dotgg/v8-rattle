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
use crate::lib::absl::types::span::Span;
use crate::lib::functional::__bind_front_t;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::src::common::globals::CreateArgumentsType;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKeyI32I32, HashKeyI32U32, HashKeyI8, HashKeyU16, HashKeyU32, HashKeyU8, HashKeyUsize, HashKeyWasmCodePointer,
};
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::AssertHashEqConsistentImplClosure;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::StatusRepToStringClosure;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::status_builder::SetCodeClosure;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKeyBinding, HashKeyBinding_2, HashKeyNode, HashKeyScope,
};
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{HashKeyItem, HashKeyUsizePair};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKeyDFAStateHashEqHash, HashKeyDFAStateStateHash, HashKeyFastTypeIdType, HashKeyI32VectorDictionaryEntry,
    HashKeyPrefilter, HashKeyRegexp, HashKeySnapshotScopeId, HashKeyStringDictionaryEntry,
    HashKeyU16VectorDictionaryEntry, HashKeyU8VectorDictionaryEntry,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::fuzzing_bit_gen::{
    FuzzingBitGenInvokeMockClosure, FuzzingBitGenInvokeMockClosure_2,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::init_fuzztest::{ListRegisteredTestsClosure, RunSpecifiedFuzzTestClosure};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplFieldTypeAggregateOfImpl,
    AggregateOfImplFieldTypeVectorSequenceContainerOfImpl, AggregateOfImplFn, AggregateOfImplModule,
    AggregateOfImplModuleGraphSpec, AggregateOfImplRecursionGroup, AggregateOfImplSourceModuleSpec,
    AggregateOfImplStringArbitraryImplStringTuple,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImplString;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    SequenceContainerOfImplFieldType, SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::MapImplValue;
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
    AggregatePrinterPrintCorpusValueClosureFieldType, AggregatePrinterPrintCorpusValueClosureFloat32,
    AggregatePrinterPrintCorpusValueClosureFunctionType, AggregatePrinterPrintCorpusValueClosureI32ArbitraryImpl,
    AggregatePrinterPrintCorpusValueClosureI32InRangeImplSimd128,
    AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode,
    AggregatePrinterPrintCorpusValueClosureI32SetTuple, AggregatePrinterPrintCorpusValueClosureI32VectorTuple,
    AggregatePrinterPrintCorpusValueClosureNo_3, AggregatePrinterPrintCorpusValueClosureRecursionGroup,
    AggregatePrinterPrintCorpusValueClosureSimd128Array,
    AggregatePrinterPrintCorpusValueClosureSimd128DomainFuzzBinopOp,
    AggregatePrinterPrintCorpusValueClosureSimd128DomainSimd128Array,
    AggregatePrinterPrintCorpusValueClosureSimd128DomainSimd128Domain,
    AggregatePrinterPrintCorpusValueClosureStringPair, AggregatePrinterPrintCorpusValueClosureStringTuple,
    AggregatePrinterPrintCorpusValueClosureU16, AggregatePrinterPrintCorpusValueClosureU8InRangeImpl,
    AggregatePrinterPrintCorpusValueClosureU8VectorDomain,
    AggregatePrinterPrintCorpusValueClosureU8VectorSequenceContainerOfImplBool,
    AggregatePrinterPrintCorpusValueClosureU8VectorSequenceContainerOfImplI32,
    AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplSimd128,
    AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplWasmOpcode,
    AggregatePrinterPrintCorpusValueClosureWasmOpcodeTuple, AggregatePrinterPrintCorpusValueClosureYes,
    AggregatePrinterPrintCorpusValueClosure_2,
};
#[cfg(feature = "v8")]
use crate::lib::absl::strings::str_format::FormatRawSink;
#[cfg(feature = "v8")]
use crate::src::api::api::RetryCustomAllocateClosure;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::JSFunctionRef;
#[cfg(feature = "v8")]
use crate::src::copies::compiler::turboshaft::wasm_wrappers::{
    WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure,
    WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2,
};
#[cfg(feature = "v8")]
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::HashtableFreeFunctionsAccessEraseIfClosure;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::object_allocator::{
    ObjectAllocatorOutOfLineAllocateImplClosure, ObjectAllocatorOutOfLineAllocateImplClosure_2,
};
#[cfg(feature = "v8")]
use crate::src::heap::factory::Factory;
#[cfg(feature = "v8")]
use crate::src::heap::factory_base::NewJSDispatchHandleClosure;
#[cfg(feature = "v8")]
use crate::src::heap::heap::{AllocateExternalBackingStoreClosure, CollectGarbageWithRetryClosure};
#[cfg(feature = "v8")]
use crate::src::heap::heap_allocator::AllocateRawSlowPathClosure;
#[cfg(feature = "v8")]
use crate::src::heap::local_factory::LocalFactory;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{
    BuildForOfNextFallbackClosure, BuildForOfNextFallbackClosure_2, BuildForOfNextFallbackClosure_3,
    BuildGetKeyedPropertyClosure, MaglevGraphBuilder, MaglevGraphBuilderBuildCallKnownJSFunctionClosure,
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
    MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_3, MaglevGraphBuilderTryBuildNamedAccessClosure,
    MaglevGraphBuilderTryBuildNamedAccessClosureFn, MaglevGraphBuilderTryBuildNewConsStringClosure,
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
    MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3, TryBuildLoadNamedPropertyClosure,
    TryReduceArrayIteratorForOfNextClosure, TryReduceArrayIteratorForOfNextClosure_2,
    TryReduceArrayIteratorForOfNextClosure_3, TryReduceCollectionIteratorPrototypeNextClosure,
    VisitDefineKeyedOwnPropertyClosure, VisitDefineNamedOwnPropertyHelperClosure,
    VisitGetNamedPropertyFromSuperClosure, VisitGetPrivateFieldClosure, VisitSetKeyedPropertyClosure,
    VisitSetNamedPropertyClosure, VisitSetPrivateFieldClosure,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_optimizer::{
    MaglevGraphOptimizer, MaglevGraphOptimizerVisitCallClosure, SubgraphMaglevGraphOptimizer,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_loop_peeler::RemovePeeledBodyValuesFromBackedgeKNAsClosure;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::{
    MaglevReducerBranchBuilder, MaglevReducerBuildFloat64SignClosure, MaglevReducerBuildFloat64SignClosure_2,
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
    MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIncludesClosureMaglevGraphBuilder_2,
    MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIncludesClosureMaglevGraphBuilder_4,
    MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIncludesClosureMaglevGraphOptimizer_2,
    MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIncludesClosureMaglevGraphOptimizer_4,
    MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIndexOfClosureMaglevGraphBuilder_2,
    MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIndexOfClosureMaglevGraphBuilder_4,
    MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIndexOfClosureMaglevGraphOptimizer_2,
    MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIndexOfClosureMaglevGraphOptimizer_3, ReduceResult,
};
#[cfg(feature = "v8")]
use crate::src::objects::backing_store::{
    BackingStoreTryAllocateAndPartiallyCommitMemoryClosure, BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2,
};
#[cfg(feature = "v8")]
use crate::src::regexp::x64::regexp_macro_assembler_x64::{
    RegExpMacroAssemblerX64SkipUntilBitInTableClosure, SkipUntilOneOfMasked3Closure,
};
#[cfg(feature = "v8")]
use crate::src::utils::boxed_float::Float32;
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
    HashKeyHasInPrototypeChain, HashKeyHeapConstant, HashKeyHeapObject, HashKeyHeapObjectHeader,
    HashKeyHeapObjectHeader_2, HashKeyHeapObjectHeader_3, HashKeyHoleyFloat64Constant,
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
    HashKeyMaybeGrowFastElements, HashKeyMemoryAddress, HashKeyMigrateMapIfNeeded, HashKeyMutablePage,
    HashKeyNewConsString, HashKeyNodeBase, HashKeyNone, HashKeyNormalPage, HashKeyNumberToString, HashKeyObjectField,
    HashKeyObjectIsArray, HashKeyOpIndex, HashKeyOpIndexPair, HashKeyPackNode, HashKeyPhi, HashKeyPhi_2,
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
    HashKeyStringSubstring, HashKeyStringTagged, HashKeyStringV, HashKeyStringView, HashKeySwitch,
    HashKeyTaggedCountLeadingZeros, HashKeyTaggedEqual, HashKeyTaggedIndexConstant, HashKeyTaggedNotEqual,
    HashKeyTestInstanceOf, HashKeyTestTypeOf, HashKeyTestUndetectable, HashKeyThrow, HashKeyThrowIfNotCallable,
    HashKeyThrowIfNotSuperConstructor, HashKeyThrowReferenceErrorIfTdzHole, HashKeyThrowSuperAlreadyCalledIfNotTdzHole,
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
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;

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

pub type FunctionRef_2 =
    FunctionRef<unsafe fn(*mut Status, usize, basic_string_view<i8, CharTraitsI8>, usize, *mut basic_string<i8>)>;

#[cfg(feature = "v8")]
pub type FunctionRef_3 = FunctionRef<unsafe fn(usize, *mut ValueNode) -> bool>;

pub type FunctionRef_4 = FunctionRef<unsafe fn(usize, usize) -> usize>;

#[cfg(feature = "unittests")]
pub type FunctionRef_5 = FunctionRef<unsafe fn(usize, u32, u32) -> Float32>;

#[cfg(feature = "v8")]
pub type FunctionRef_6 = FunctionRef<unsafe fn(usize, *mut MaglevReducerBranchBuilder<MaglevGraphBuilder>) -> i32>;

#[cfg(feature = "v8")]
pub type FunctionRef_7 = FunctionRef<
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
pub type FunctionRef_8 = FunctionRef<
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

#[cfg(feature = "v8")]
pub type FunctionRef_9 = FunctionRef<unsafe fn(usize, i32) -> ReduceResult>;

#[cfg(feature = "v8")]
pub type FunctionRef_10 = FunctionRef<unsafe fn(usize, *mut ValueNode) -> ReduceResult>;

#[cfg(feature = "v8")]
pub type FunctionRef_11 = FunctionRef<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult>;

#[cfg(feature = "unittests")]
pub type FunctionRef_12 =
    FunctionRef<unsafe fn(usize, usize, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>)>;

#[cfg(feature = "unittests")]
pub type FunctionRef_13 = FunctionRef<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, CharTraitsI8>)>;

pub type FunctionRef_14 = FunctionRef<unsafe fn(usize, *const ctrl_t, *mut rt::c_void)>;

pub type FunctionRef_15 = FunctionRef<unsafe fn(usize, basic_string_view<i8, CharTraitsI8>)>;

pub type FunctionRef_16 = FunctionRef<unsafe fn(usize, basic_string_view<i8, CharTraitsI8>, Span<basic_string<i8>>)>;

pub type FunctionRef_17 = FunctionRef<unsafe fn(usize, basic_string_view<i8, CharTraitsI8>, *const Cord)>;

#[cfg(feature = "unittests")]
pub type FunctionRef_18 =
    FunctionRef<unsafe fn(usize, basic_string_view<i8, CharTraitsI8>, usize, *mut FuzzTestFuzzerImplInput)>;

pub type FunctionRef_19 = FunctionRef<unsafe fn(usize, usize, i32)>;

pub type FunctionRef_20 = FunctionRef<unsafe fn(usize, u8, u8)>;

pub type FunctionRef_21 = FunctionRef<unsafe fn(usize, *mut rt::c_void, usize)>;

impl FunctionRef_14 {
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

impl FunctionRef_17 {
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
    pub unsafe fn call_3(self, args: T) -> U { rt::known(self.invoker)(rt::same_bytes(self.ptr), args) }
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
    pub unsafe fn call_4(self, args: T) { rt::known(self.invoker)(rt::same_bytes(self.ptr), args); }
}

pub trait New<T, F>: Sized {
    unsafe fn new(p1: in_place_t, f: T) -> Self;
}

#[cfg(feature = "unittests")]
impl New<*mut ForEachInputClosure, ForEachInputClosure> for FunctionRef_2 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut ForEachInputClosure) -> Self {
        FunctionRef_2::new_in_place_t_for_each_input_closure(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut RunCommandClosure, RunCommandClosure> for FunctionRef<unsafe fn(usize) -> bool> {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut RunCommandClosure) -> Self {
        FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_run_command_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const RetryCustomAllocateClosure, *const RetryCustomAllocateClosure>
    for FunctionRef<unsafe fn(usize) -> bool>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const RetryCustomAllocateClosure) -> Self {
        FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_retry_custom_allocate_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const ObjectAllocatorOutOfLineAllocateImplClosure, *const ObjectAllocatorOutOfLineAllocateImplClosure>
    for FunctionRef<unsafe fn(usize) -> bool>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const ObjectAllocatorOutOfLineAllocateImplClosure) -> Self {
        FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_out_of_line_allocate_impl_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const ObjectAllocatorOutOfLineAllocateImplClosure_2, *const ObjectAllocatorOutOfLineAllocateImplClosure_2>
    for FunctionRef<unsafe fn(usize) -> bool>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const ObjectAllocatorOutOfLineAllocateImplClosure_2) -> Self {
        FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_out_of_line_allocate_impl_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const NewJSDispatchHandleClosure<LocalFactory>, *const NewJSDispatchHandleClosure<LocalFactory>>
    for FunctionRef<unsafe fn(usize) -> bool>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const NewJSDispatchHandleClosure<LocalFactory>) -> Self {
        FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_new_js_dispatch_handle_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const NewJSDispatchHandleClosure<Factory>, *const NewJSDispatchHandleClosure<Factory>>
    for FunctionRef<unsafe fn(usize) -> bool>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const NewJSDispatchHandleClosure<Factory>) -> Self {
        FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_new_js_dispatch_handle_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const AllocateRawSlowPathClosure, *const AllocateRawSlowPathClosure>
    for FunctionRef<unsafe fn(usize) -> bool>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const AllocateRawSlowPathClosure) -> Self {
        FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_allocate_raw_slow_path_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const CollectGarbageWithRetryClosure, *const CollectGarbageWithRetryClosure>
    for FunctionRef<unsafe fn(usize) -> bool>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const CollectGarbageWithRetryClosure) -> Self {
        FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_collect_garbage_with_retry_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const AllocateExternalBackingStoreClosure, *const AllocateExternalBackingStoreClosure>
    for FunctionRef<unsafe fn(usize) -> bool>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const AllocateExternalBackingStoreClosure) -> Self {
        FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_allocate_external_backing_store_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const BackingStoreTryAllocateAndPartiallyCommitMemoryClosure,
        *const BackingStoreTryAllocateAndPartiallyCommitMemoryClosure,
    > for FunctionRef<unsafe fn(usize) -> bool>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const BackingStoreTryAllocateAndPartiallyCommitMemoryClosure) -> Self {
        FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_try_allocate_and_partially_commit_memory_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2,
        *const BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2,
    > for FunctionRef<unsafe fn(usize) -> bool>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2) -> Self {
        FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_try_allocate_and_partially_commit_memory_closure_2(
            p1, f,
        )
    }
}

#[cfg(feature = "v8")]
impl New<*const NewNativeModuleClosure, *const NewNativeModuleClosure> for FunctionRef<unsafe fn(usize) -> bool> {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const NewNativeModuleClosure) -> Self {
        FunctionRef::<unsafe fn(usize) -> bool>::new_in_place_t_new_native_module_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const RemovePeeledBodyValuesFromBackedgeKNAsClosure, *const RemovePeeledBodyValuesFromBackedgeKNAsClosure>
    for FunctionRef_3
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const RemovePeeledBodyValuesFromBackedgeKNAsClosure) -> Self {
        FunctionRef_3::new_in_place_t_remove_peeled_body_values_from_backedge_knas_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyHeapObjectHeader, HashKeyHeapObjectHeader> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyHeapObjectHeader) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyHeapObjectHeader_2, HashKeyHeapObjectHeader_2> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyHeapObjectHeader_2) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_2(p1, f)
    }
}

#[cfg(feature = "redline")]
impl New<*mut HashKeyBinding, HashKeyBinding> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBinding) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_3(p1, f)
    }
}

#[cfg(feature = "redline")]
impl New<*mut HashKeyNode, HashKeyNode> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyNode) -> Self { FunctionRef_4::new_in_place_t_hash_eq_hash_4(p1, f) }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyAstRawString, HashKeyAstRawString> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyAstRawString) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_5(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInstruction, HashKeyInstruction> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInstruction) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_6(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyAllocateOp, HashKeyAllocateOp> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyAllocateOp) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_7(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyPackNode, HashKeyPackNode> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyPackNode) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_8(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBasicBlock, HashKeyBasicBlock> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBasicBlock) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_9(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyNodeBase, HashKeyNodeBase> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyNodeBase) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_10(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyHeapObjectHeader_3, HashKeyHeapObjectHeader_3> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyHeapObjectHeader_3) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_11(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut HashKeyDFAStateHashEqHash, HashKeyDFAStateHashEqHash> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyDFAStateHashEqHash) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_12(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut HashKeyRegexp, HashKeyRegexp> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyRegexp) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_13(p1, f)
    }
}

#[cfg(feature = "redline")]
impl New<*mut HashKeyBinding_2, HashKeyBinding_2> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBinding_2) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_14(p1, f)
    }
}

#[cfg(feature = "redline")]
impl New<*mut HashKeyScope, HashKeyScope> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyScope) -> Self { FunctionRef_4::new_in_place_t_hash_eq_hash_15(p1, f) }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyIsolate, HashKeyIsolate> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyIsolate) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_16(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyNormalPage, HashKeyNormalPage> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyNormalPage) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_17(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBlock, HashKeyBlock> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBlock) -> Self { FunctionRef_4::new_in_place_t_hash_eq_hash_18(p1, f) }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBasicBlock_2, HashKeyBasicBlock_2> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBasicBlock_2) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_19(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyDeoptFrame, HashKeyDeoptFrame> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyDeoptFrame) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_20(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInlinedAllocation, HashKeyInlinedAllocation> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInlinedAllocation) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_21(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadTaggedField, HashKeyLoadTaggedField> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadTaggedField) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_22(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyAbort, HashKeyAbort> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyAbort) -> Self { FunctionRef_4::new_in_place_t_hash_eq_hash_23(p1, f) }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyAllocateElementsArray, HashKeyAllocateElementsArray> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyAllocateElementsArray) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_24(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyAllocationBlock, HashKeyAllocationBlock> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyAllocationBlock) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_25(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyArgumentsElements, HashKeyArgumentsElements> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyArgumentsElements) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_26(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyArgumentsLength, HashKeyArgumentsLength> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyArgumentsLength) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_27(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyAssertInt32, HashKeyAssertInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyAssertInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_28(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyAssertPeeled, HashKeyAssertPeeled> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyAssertPeeled) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_29(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyAssertRangeFloat64, HashKeyAssertRangeFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyAssertRangeFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_30(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyAssertRangeInt32, HashKeyAssertRangeInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyAssertRangeInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_31(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyAssumeMap, HashKeyAssumeMap> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyAssumeMap) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_32(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyAssumeType, HashKeyAssumeType> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyAssumeType) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_33(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBigIntBinaryOperation, HashKeyBigIntBinaryOperation> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBigIntBinaryOperation) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_34(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBigIntCompare, HashKeyBigIntCompare> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBigIntCompare) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_35(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBigIntNegate, HashKeyBigIntNegate> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBigIntNegate) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_36(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBranchIfFloat64Compare, HashKeyBranchIfFloat64Compare> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBranchIfFloat64Compare) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_37(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBranchIfFloat64IsHole, HashKeyBranchIfFloat64IsHole> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBranchIfFloat64IsHole) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_38(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBranchIfFloat64IsUndefinedOrHole, HashKeyBranchIfFloat64IsUndefinedOrHole> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBranchIfFloat64IsUndefinedOrHole) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_39(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBranchIfFloat64ToBooleanTrue, HashKeyBranchIfFloat64ToBooleanTrue> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBranchIfFloat64ToBooleanTrue) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_40(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBranchIfHoleyFloat64ToBooleanTrue, HashKeyBranchIfHoleyFloat64ToBooleanTrue> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBranchIfHoleyFloat64ToBooleanTrue) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_41(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBranchIfInt32BitwiseAndNonZero, HashKeyBranchIfInt32BitwiseAndNonZero> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBranchIfInt32BitwiseAndNonZero) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_42(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBranchIfInt32Compare, HashKeyBranchIfInt32Compare> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBranchIfInt32Compare) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_43(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBranchIfInt32ToBooleanTrue, HashKeyBranchIfInt32ToBooleanTrue> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBranchIfInt32ToBooleanTrue) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_44(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBranchIfIntPtrToBooleanTrue, HashKeyBranchIfIntPtrToBooleanTrue> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBranchIfIntPtrToBooleanTrue) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_45(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBranchIfJSReceiver, HashKeyBranchIfJSReceiver> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBranchIfJSReceiver) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_46(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBranchIfReferenceEqual, HashKeyBranchIfReferenceEqual> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBranchIfReferenceEqual) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_47(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBranchIfRootConstant, HashKeyBranchIfRootConstant> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBranchIfRootConstant) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_48(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBranchIfSmi, HashKeyBranchIfSmi> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBranchIfSmi) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_49(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBranchIfToBooleanTrue, HashKeyBranchIfToBooleanTrue> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBranchIfToBooleanTrue) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_50(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBranchIfTypedArrayBounds, HashKeyBranchIfTypedArrayBounds> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBranchIfTypedArrayBounds) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_51(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBranchIfUint32Compare, HashKeyBranchIfUint32Compare> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBranchIfUint32Compare) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_52(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBranchIfUndefinedOrNull, HashKeyBranchIfUndefinedOrNull> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBranchIfUndefinedOrNull) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_53(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBranchIfUndetectable, HashKeyBranchIfUndetectable> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBranchIfUndetectable) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_54(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBuiltinStringFromCharCode, HashKeyBuiltinStringFromCharCode> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBuiltinStringFromCharCode) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_55(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt, HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt>
    for FunctionRef_4
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_56(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCall, HashKeyCall> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCall) -> Self { FunctionRef_4::new_in_place_t_hash_eq_hash_57(p1, f) }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCallBuiltin, HashKeyCallBuiltin> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCallBuiltin) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_58(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCallForwardVarargs, HashKeyCallForwardVarargs> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCallForwardVarargs) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_59(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCallKnownApiFunction, HashKeyCallKnownApiFunction> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCallKnownApiFunction) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_60(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCallKnownBuiltin, HashKeyCallKnownBuiltin> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCallKnownBuiltin) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_61(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCallKnownJSFunction, HashKeyCallKnownJSFunction> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCallKnownJSFunction) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_62(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCallRuntime, HashKeyCallRuntime> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCallRuntime) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_63(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCallSelf, HashKeyCallSelf> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCallSelf) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_64(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCallWithArrayLike, HashKeyCallWithArrayLike> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCallWithArrayLike) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_65(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCallWithSpread, HashKeyCallWithSpread> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCallWithSpread) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_66(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyChangeFloat64ToHoleyFloat64, HashKeyChangeFloat64ToHoleyFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyChangeFloat64ToHoleyFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_67(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyChangeInt32ToFloat64, HashKeyChangeInt32ToFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyChangeInt32ToFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_68(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyChangeInt32ToHoleyFloat64, HashKeyChangeInt32ToHoleyFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyChangeInt32ToHoleyFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_69(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyChangeIntPtrToFloat64, HashKeyChangeIntPtrToFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyChangeIntPtrToFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_70(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyChangeUint32ToFloat64, HashKeyChangeUint32ToFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyChangeUint32ToFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_71(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyChangeUint32ToHoleyFloat64, HashKeyChangeUint32ToHoleyFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyChangeUint32ToHoleyFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_72(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckCacheIndicesNotCleared, HashKeyCheckCacheIndicesNotCleared> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckCacheIndicesNotCleared) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_73(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckConstructResult, HashKeyCheckConstructResult> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckConstructResult) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_74(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckDerivedConstructResult, HashKeyCheckDerivedConstructResult> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckDerivedConstructResult) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_75(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckDetectableCallable, HashKeyCheckDetectableCallable> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckDetectableCallable) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_76(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckDynamicValue, HashKeyCheckDynamicValue> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckDynamicValue) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_77(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckFloat64IsSmi, HashKeyCheckFloat64IsSmi> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckFloat64IsSmi) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_78(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckFloat64SameValue, HashKeyCheckFloat64SameValue> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckFloat64SameValue) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_79(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckHeapObject, HashKeyCheckHeapObject> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckHeapObject) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_80(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckHoleyFloat64IsSmi, HashKeyCheckHoleyFloat64IsSmi> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckHoleyFloat64IsSmi) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_81(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckHoleyFloat64NotHoleOrUndefined, HashKeyCheckHoleyFloat64NotHoleOrUndefined>
    for FunctionRef_4
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckHoleyFloat64NotHoleOrUndefined) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_82(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckHomomorphicMap, HashKeyCheckHomomorphicMap> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckHomomorphicMap) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_83(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckInstanceType, HashKeyCheckInstanceType> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckInstanceType) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_84(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckInt32Condition, HashKeyCheckInt32Condition> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckInt32Condition) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_85(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckInt32IsSmi, HashKeyCheckInt32IsSmi> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckInt32IsSmi) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_86(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckIntPtrIsSmi, HashKeyCheckIntPtrIsSmi> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckIntPtrIsSmi) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_87(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckJSDataViewBounds, HashKeyCheckJSDataViewBounds> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckJSDataViewBounds) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_88(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckJSReceiverOrNullOrUndefined, HashKeyCheckJSReceiverOrNullOrUndefined> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckJSReceiverOrNullOrUndefined) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_89(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckMaglevType, HashKeyCheckMaglevType> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckMaglevType) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_90(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckMaps, HashKeyCheckMaps> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckMaps) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_91(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckMapsWithAlreadyLoadedMap, HashKeyCheckMapsWithAlreadyLoadedMap> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckMapsWithAlreadyLoadedMap) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_92(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckMapsWithMigration, HashKeyCheckMapsWithMigration> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckMapsWithMigration) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_93(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckMapsWithMigrationAndDeopt, HashKeyCheckMapsWithMigrationAndDeopt> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckMapsWithMigrationAndDeopt) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_94(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckNotHole, HashKeyCheckNotHole> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckNotHole) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_95(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckNotUndefined, HashKeyCheckNotUndefined> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckNotUndefined) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_96(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckNumber, HashKeyCheckNumber> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckNumber) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_97(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckSmi, HashKeyCheckSmi> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckSmi) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_98(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckString, HashKeyCheckString> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckString) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_99(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckStringOrOddball, HashKeyCheckStringOrOddball> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckStringOrOddball) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_100(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckStringOrStringWrapper, HashKeyCheckStringOrStringWrapper> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckStringOrStringWrapper) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_101(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckSymbol, HashKeyCheckSymbol> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckSymbol) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_102(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckTypedArrayBounds, HashKeyCheckTypedArrayBounds> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckTypedArrayBounds) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_103(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckTypedArrayValid, HashKeyCheckTypedArrayValid> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckTypedArrayValid) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_104(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckUint32IsSmi, HashKeyCheckUint32IsSmi> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckUint32IsSmi) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_105(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckValue, HashKeyCheckValue> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckValue) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_106(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckValueEqualsInt32, HashKeyCheckValueEqualsInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckValueEqualsInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_107(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckValueEqualsString, HashKeyCheckValueEqualsString> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckValueEqualsString) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_108(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedFloat64ToInt32, HashKeyCheckedFloat64ToInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedFloat64ToInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_109(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedFloat64ToSmiSizedInt32, HashKeyCheckedFloat64ToSmiSizedInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedFloat64ToSmiSizedInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_110(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedFloat64ToUint32, HashKeyCheckedFloat64ToUint32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedFloat64ToUint32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_111(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedHoleyFloat64ToFloat64, HashKeyCheckedHoleyFloat64ToFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedHoleyFloat64ToFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_112(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedHoleyFloat64ToInt32, HashKeyCheckedHoleyFloat64ToInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedHoleyFloat64ToInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_113(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedHoleyFloat64ToSmiSizedInt32, HashKeyCheckedHoleyFloat64ToSmiSizedInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedHoleyFloat64ToSmiSizedInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_114(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedHoleyFloat64ToUint32, HashKeyCheckedHoleyFloat64ToUint32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedHoleyFloat64ToUint32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_115(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedInt32ToUint32, HashKeyCheckedInt32ToUint32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedInt32ToUint32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_116(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedIntPtrToInt32, HashKeyCheckedIntPtrToInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedIntPtrToInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_117(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedIntPtrToUint32, HashKeyCheckedIntPtrToUint32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedIntPtrToUint32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_118(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedInternalizedString, HashKeyCheckedInternalizedString> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedInternalizedString) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_119(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedNumberOrOddballToFloat64, HashKeyCheckedNumberOrOddballToFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedNumberOrOddballToFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_120(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedNumberOrOddballToHoleyFloat64, HashKeyCheckedNumberOrOddballToHoleyFloat64>
    for FunctionRef_4
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedNumberOrOddballToHoleyFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_121(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedNumberOrOddballToUint8Clamped, HashKeyCheckedNumberOrOddballToUint8Clamped>
    for FunctionRef_4
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedNumberOrOddballToUint8Clamped) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_122(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedNumberToFloat64, HashKeyCheckedNumberToFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedNumberToFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_123(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedNumberToInt32, HashKeyCheckedNumberToInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedNumberToInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_124(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedObjectToIndex, HashKeyCheckedObjectToIndex> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedObjectToIndex) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_125(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedSmiDecrement, HashKeyCheckedSmiDecrement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedSmiDecrement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_126(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedSmiIncrement, HashKeyCheckedSmiIncrement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedSmiIncrement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_127(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedSmiSizedInt32, HashKeyCheckedSmiSizedInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedSmiSizedInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_128(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedSmiTagFloat64, HashKeyCheckedSmiTagFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedSmiTagFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_129(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedSmiTagHoleyFloat64, HashKeyCheckedSmiTagHoleyFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedSmiTagHoleyFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_130(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedSmiTagInt32, HashKeyCheckedSmiTagInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedSmiTagInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_131(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedSmiTagIntPtr, HashKeyCheckedSmiTagIntPtr> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedSmiTagIntPtr) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_132(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedSmiTagUint32, HashKeyCheckedSmiTagUint32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedSmiTagUint32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_133(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedSmiUntag, HashKeyCheckedSmiUntag> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedSmiUntag) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_134(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckedUint32ToInt32, HashKeyCheckedUint32ToInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckedUint32ToInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_135(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCheckpointedJump, HashKeyCheckpointedJump> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCheckpointedJump) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_136(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyConsStringMap, HashKeyConsStringMap> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyConsStringMap) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_137(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyConstantGapMove, HashKeyConstantGapMove> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyConstantGapMove) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_138(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyConstruct, HashKeyConstruct> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyConstruct) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_139(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyConstructForwardVarargs, HashKeyConstructForwardVarargs> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyConstructForwardVarargs) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_140(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyConstructWithSpread, HashKeyConstructWithSpread> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyConstructWithSpread) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_141(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyConvertHoleToUndefined, HashKeyConvertHoleToUndefined> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyConvertHoleToUndefined) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_142(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyConvertReceiver, HashKeyConvertReceiver> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyConvertReceiver) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_143(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCreateArrayLiteral, HashKeyCreateArrayLiteral> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCreateArrayLiteral) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_144(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCreateClosure, HashKeyCreateClosure> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCreateClosure) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_145(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCreateFastArrayElements, HashKeyCreateFastArrayElements> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCreateFastArrayElements) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_146(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCreateFunctionContext, HashKeyCreateFunctionContext> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCreateFunctionContext) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_147(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCreateObjectLiteral, HashKeyCreateObjectLiteral> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCreateObjectLiteral) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_148(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCreateRegExpLiteral, HashKeyCreateRegExpLiteral> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCreateRegExpLiteral) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_149(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCreateShallowArrayLiteral, HashKeyCreateShallowArrayLiteral> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCreateShallowArrayLiteral) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_150(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCreateShallowObjectLiteral, HashKeyCreateShallowObjectLiteral> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCreateShallowObjectLiteral) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_151(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyDead, HashKeyDead> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyDead) -> Self { FunctionRef_4::new_in_place_t_hash_eq_hash_152(p1, f) }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyDeadValue, HashKeyDeadValue> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyDeadValue) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_153(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyDebugBreak, HashKeyDebugBreak> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyDebugBreak) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_154(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyDefineKeyedOwnGeneric, HashKeyDefineKeyedOwnGeneric> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyDefineKeyedOwnGeneric) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_155(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyDefineNamedOwnGeneric, HashKeyDefineNamedOwnGeneric> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyDefineNamedOwnGeneric) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_156(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyDeleteProperty, HashKeyDeleteProperty> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyDeleteProperty) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_157(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyDeopt, HashKeyDeopt> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyDeopt) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_158(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyEnsureWritableFastElements, HashKeyEnsureWritableFastElements> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyEnsureWritableFastElements) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_159(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyExtendPropertiesBackingStore, HashKeyExtendPropertiesBackingStore> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyExtendPropertiesBackingStore) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_160(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFastCreateClosure, HashKeyFastCreateClosure> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFastCreateClosure) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_161(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64Abs, HashKeyFloat64Abs> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64Abs) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_162(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64Add, HashKeyFloat64Add> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64Add) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_163(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64Compare, HashKeyFloat64Compare> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64Compare) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_164(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64Constant, HashKeyFloat64Constant> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64Constant) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_165(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64CountLeadingZeros, HashKeyFloat64CountLeadingZeros> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64CountLeadingZeros) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_166(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64Divide, HashKeyFloat64Divide> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64Divide) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_167(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64Exponentiate, HashKeyFloat64Exponentiate> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64Exponentiate) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_168(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64Ieee754Binary, HashKeyFloat64Ieee754Binary> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64Ieee754Binary) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_169(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64Ieee754Unary, HashKeyFloat64Ieee754Unary> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64Ieee754Unary) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_170(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64Max, HashKeyFloat64Max> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64Max) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_171(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64Min, HashKeyFloat64Min> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64Min) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_172(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64Modulus, HashKeyFloat64Modulus> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64Modulus) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_173(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64Multiply, HashKeyFloat64Multiply> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64Multiply) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_174(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64Negate, HashKeyFloat64Negate> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64Negate) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_175(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64Round, HashKeyFloat64Round> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64Round) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_176(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64RoundToFloat32, HashKeyFloat64RoundToFloat32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64RoundToFloat32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_177(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64SameValue, HashKeyFloat64SameValue> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64SameValue) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_178(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64SpeculateSafeAdd, HashKeyFloat64SpeculateSafeAdd> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64SpeculateSafeAdd) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_179(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64Sqrt, HashKeyFloat64Sqrt> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64Sqrt) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_180(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64Subtract, HashKeyFloat64Subtract> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64Subtract) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_181(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64ToBoolean, HashKeyFloat64ToBoolean> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64ToBoolean) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_182(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64ToSilencedFloat64, HashKeyFloat64ToSilencedFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64ToSilencedFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_183(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64ToString, HashKeyFloat64ToString> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64ToString) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_184(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64ToTagged, HashKeyFloat64ToTagged> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64ToTagged) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_185(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFloat64ToUint8Clamped, HashKeyFloat64ToUint8Clamped> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFloat64ToUint8Clamped) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_186(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyForInNext, HashKeyForInNext> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyForInNext) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_187(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyForInPrepare, HashKeyForInPrepare> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyForInPrepare) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_188(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFulfillPromise, HashKeyFulfillPromise> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFulfillPromise) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_189(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyFunctionEntryStackCheck, HashKeyFunctionEntryStackCheck> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFunctionEntryStackCheck) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_190(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGapMove, HashKeyGapMove> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGapMove) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_191(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGeneratorRestoreRegister, HashKeyGeneratorRestoreRegister> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGeneratorRestoreRegister) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_192(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGeneratorStore, HashKeyGeneratorStore> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGeneratorStore) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_193(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericAdd, HashKeyGenericAdd> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericAdd) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_194(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericBitwiseAnd, HashKeyGenericBitwiseAnd> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericBitwiseAnd) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_195(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericBitwiseNot, HashKeyGenericBitwiseNot> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericBitwiseNot) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_196(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericBitwiseOr, HashKeyGenericBitwiseOr> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericBitwiseOr) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_197(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericBitwiseXor, HashKeyGenericBitwiseXor> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericBitwiseXor) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_198(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericDecrement, HashKeyGenericDecrement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericDecrement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_199(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericDivide, HashKeyGenericDivide> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericDivide) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_200(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericEqual, HashKeyGenericEqual> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericEqual) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_201(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericExponentiate, HashKeyGenericExponentiate> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericExponentiate) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_202(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericGreaterThan, HashKeyGenericGreaterThan> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericGreaterThan) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_203(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericGreaterThanOrEqual, HashKeyGenericGreaterThanOrEqual> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericGreaterThanOrEqual) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_204(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericIncrement, HashKeyGenericIncrement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericIncrement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_205(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericLessThan, HashKeyGenericLessThan> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericLessThan) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_206(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericLessThanOrEqual, HashKeyGenericLessThanOrEqual> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericLessThanOrEqual) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_207(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericModulus, HashKeyGenericModulus> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericModulus) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_208(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericMultiply, HashKeyGenericMultiply> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericMultiply) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_209(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericNegate, HashKeyGenericNegate> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericNegate) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_210(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericShiftLeft, HashKeyGenericShiftLeft> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericShiftLeft) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_211(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericShiftRight, HashKeyGenericShiftRight> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericShiftRight) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_212(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericShiftRightLogical, HashKeyGenericShiftRightLogical> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericShiftRightLogical) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_213(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericStrictEqual, HashKeyGenericStrictEqual> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericStrictEqual) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_214(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGenericSubtract, HashKeyGenericSubtract> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGenericSubtract) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_215(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGetContinuationPreservedEmbedderData, HashKeyGetContinuationPreservedEmbedderData>
    for FunctionRef_4
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGetContinuationPreservedEmbedderData) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_216(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGetIterator, HashKeyGetIterator> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGetIterator) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_217(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGetKeyedGeneric, HashKeyGetKeyedGeneric> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGetKeyedGeneric) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_218(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGetSecondReturnedValue, HashKeyGetSecondReturnedValue> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGetSecondReturnedValue) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_219(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyGetTemplateObject, HashKeyGetTemplateObject> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyGetTemplateObject) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_220(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyHandleNoHeapWritesInterrupt, HashKeyHandleNoHeapWritesInterrupt> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyHandleNoHeapWritesInterrupt) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_221(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyHasInPrototypeChain, HashKeyHasInPrototypeChain> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyHasInPrototypeChain) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_222(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyHeapConstant, HashKeyHeapConstant> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyHeapConstant) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_223(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyHoleyFloat64Constant, HashKeyHoleyFloat64Constant> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyHoleyFloat64Constant) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_224(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyHoleyFloat64IsUndefinedOrHole, HashKeyHoleyFloat64IsUndefinedOrHole> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyHoleyFloat64IsUndefinedOrHole) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_225(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyHoleyFloat64ToTagged, HashKeyHoleyFloat64ToTagged> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyHoleyFloat64ToTagged) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_226(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyIdentity, HashKeyIdentity> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyIdentity) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_227(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInitialValue, HashKeyInitialValue> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInitialValue) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_228(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32AbsWithOverflow, HashKeyInt32AbsWithOverflow> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32AbsWithOverflow) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_229(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32Add, HashKeyInt32Add> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32Add) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_230(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32AddWithOverflow, HashKeyInt32AddWithOverflow> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32AddWithOverflow) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_231(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32BitwiseAnd, HashKeyInt32BitwiseAnd> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32BitwiseAnd) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_232(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32BitwiseNot, HashKeyInt32BitwiseNot> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32BitwiseNot) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_233(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32BitwiseOr, HashKeyInt32BitwiseOr> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32BitwiseOr) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_234(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32BitwiseXor, HashKeyInt32BitwiseXor> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32BitwiseXor) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_235(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32Compare, HashKeyInt32Compare> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32Compare) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_236(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32Constant, HashKeyInt32Constant> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32Constant) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_237(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32CountLeadingZeros, HashKeyInt32CountLeadingZeros> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32CountLeadingZeros) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_238(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32Decrement, HashKeyInt32Decrement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32Decrement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_239(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32DecrementWithOverflow, HashKeyInt32DecrementWithOverflow> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32DecrementWithOverflow) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_240(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32Divide, HashKeyInt32Divide> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32Divide) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_241(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32DivideWithOverflow, HashKeyInt32DivideWithOverflow> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32DivideWithOverflow) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_242(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32Increment, HashKeyInt32Increment> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32Increment) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_243(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32IncrementWithOverflow, HashKeyInt32IncrementWithOverflow> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32IncrementWithOverflow) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_244(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32ModulusWithOverflow, HashKeyInt32ModulusWithOverflow> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32ModulusWithOverflow) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_245(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32Multiply, HashKeyInt32Multiply> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32Multiply) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_246(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32MultiplyOverflownBits, HashKeyInt32MultiplyOverflownBits> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32MultiplyOverflownBits) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_247(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32MultiplyWithOverflow, HashKeyInt32MultiplyWithOverflow> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32MultiplyWithOverflow) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_248(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32NegateWithOverflow, HashKeyInt32NegateWithOverflow> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32NegateWithOverflow) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_249(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32ShiftLeft, HashKeyInt32ShiftLeft> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32ShiftLeft) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_250(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32ShiftRight, HashKeyInt32ShiftRight> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32ShiftRight) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_251(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32ShiftRightLogical, HashKeyInt32ShiftRightLogical> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32ShiftRightLogical) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_252(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32Subtract, HashKeyInt32Subtract> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32Subtract) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_253(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32SubtractWithOverflow, HashKeyInt32SubtractWithOverflow> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32SubtractWithOverflow) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_254(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32ToBoolean, HashKeyInt32ToBoolean> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32ToBoolean) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_255(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32ToNumber, HashKeyInt32ToNumber> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32ToNumber) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_256(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32ToString, HashKeyInt32ToString> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32ToString) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_257(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyInt32ToUint8Clamped, HashKeyInt32ToUint8Clamped> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyInt32ToUint8Clamped) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_258(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyIntPtrConstant, HashKeyIntPtrConstant> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyIntPtrConstant) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_259(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyIntPtrToBoolean, HashKeyIntPtrToBoolean> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyIntPtrToBoolean) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_260(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyIntPtrToNumber, HashKeyIntPtrToNumber> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyIntPtrToNumber) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_261(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyJump, HashKeyJump> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyJump) -> Self { FunctionRef_4::new_in_place_t_hash_eq_hash_262(p1, f) }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyJumpLoop, HashKeyJumpLoop> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyJumpLoop) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_263(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadContextSlot, HashKeyLoadContextSlot> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadContextSlot) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_264(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadContextSlotNoCells, HashKeyLoadContextSlotNoCells> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadContextSlotNoCells) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_265(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadDataViewByteLength, HashKeyLoadDataViewByteLength> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadDataViewByteLength) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_266(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadDataViewDataPointer, HashKeyLoadDataViewDataPointer> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadDataViewDataPointer) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_267(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadDictionaryField, HashKeyLoadDictionaryField> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadDictionaryField) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_268(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadDoubleConstantTypedArrayElement, HashKeyLoadDoubleConstantTypedArrayElement>
    for FunctionRef_4
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadDoubleConstantTypedArrayElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_269(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadDoubleDataViewElement, HashKeyLoadDoubleDataViewElement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadDoubleDataViewElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_270(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadDoubleTypedArrayElement, HashKeyLoadDoubleTypedArrayElement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadDoubleTypedArrayElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_271(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadEnumCacheLength, HashKeyLoadEnumCacheLength> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadEnumCacheLength) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_272(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadFixedArrayElement, HashKeyLoadFixedArrayElement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadFixedArrayElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_273(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadFixedDoubleArrayElement, HashKeyLoadFixedDoubleArrayElement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadFixedDoubleArrayElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_274(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadFloat64, HashKeyLoadFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_275(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadGlobal, HashKeyLoadGlobal> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadGlobal) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_276(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadHoleyFixedDoubleArrayElement, HashKeyLoadHoleyFixedDoubleArrayElement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadHoleyFixedDoubleArrayElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_277(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadInt32, HashKeyLoadInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_278(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadInt32DataViewElement, HashKeyLoadInt32DataViewElement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadInt32DataViewElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_279(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadNamedFromSuperGeneric, HashKeyLoadNamedFromSuperGeneric> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadNamedFromSuperGeneric) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_280(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadNamedGeneric, HashKeyLoadNamedGeneric> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadNamedGeneric) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_281(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadSignedIntConstantTypedArrayElement, HashKeyLoadSignedIntConstantTypedArrayElement>
    for FunctionRef_4
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadSignedIntConstantTypedArrayElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_282(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadSignedIntTypedArrayElement, HashKeyLoadSignedIntTypedArrayElement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadSignedIntTypedArrayElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_283(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadTaggedField_2, HashKeyLoadTaggedField_2> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadTaggedField_2) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_284(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadTaggedFieldByFieldIndex, HashKeyLoadTaggedFieldByFieldIndex> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadTaggedFieldByFieldIndex) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_285(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadTypedArrayLength, HashKeyLoadTypedArrayLength> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadTypedArrayLength) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_286(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadUint32DataViewElement, HashKeyLoadUint32DataViewElement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadUint32DataViewElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_287(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadUnsignedIntConstantTypedArrayElement, HashKeyLoadUnsignedIntConstantTypedArrayElement>
    for FunctionRef_4
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadUnsignedIntConstantTypedArrayElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_288(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLoadUnsignedIntTypedArrayElement, HashKeyLoadUnsignedIntTypedArrayElement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLoadUnsignedIntTypedArrayElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_289(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyLogicalNot, HashKeyLogicalNot> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyLogicalNot) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_290(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyMajorGCForCompilerTesting, HashKeyMajorGCForCompilerTesting> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyMajorGCForCompilerTesting) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_291(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyMapPrototypeGet, HashKeyMapPrototypeGet> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyMapPrototypeGet) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_292(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyMapPrototypeGetInt32Key, HashKeyMapPrototypeGetInt32Key> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyMapPrototypeGetInt32Key) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_293(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyMaybeGrowFastElements, HashKeyMaybeGrowFastElements> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyMaybeGrowFastElements) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_294(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyMigrateMapIfNeeded, HashKeyMigrateMapIfNeeded> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyMigrateMapIfNeeded) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_295(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyNewConsString, HashKeyNewConsString> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyNewConsString) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_296(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyNumberToString, HashKeyNumberToString> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyNumberToString) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_297(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyObjectIsArray, HashKeyObjectIsArray> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyObjectIsArray) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_298(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyProcessWasmArgument, HashKeyProcessWasmArgument> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyProcessWasmArgument) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_299(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyReduceInterruptBudgetForLoop, HashKeyReduceInterruptBudgetForLoop> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyReduceInterruptBudgetForLoop) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_300(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyReduceInterruptBudgetForReturn, HashKeyReduceInterruptBudgetForReturn> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyReduceInterruptBudgetForReturn) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_301(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyRegisterInput, HashKeyRegisterInput> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyRegisterInput) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_302(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyRestLength, HashKeyRestLength> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyRestLength) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_303(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyRetain, HashKeyRetain> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyRetain) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_304(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyReturn, HashKeyReturn> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyReturn) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_305(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyReturnedValue, HashKeyReturnedValue> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyReturnedValue) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_306(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyRootConstant, HashKeyRootConstant> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyRootConstant) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_307(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeySetContinuationPreservedEmbedderData, HashKeySetContinuationPreservedEmbedderData>
    for FunctionRef_4
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeySetContinuationPreservedEmbedderData) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_308(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeySetKeyedGeneric, HashKeySetKeyedGeneric> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeySetKeyedGeneric) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_309(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeySetNamedGeneric, HashKeySetNamedGeneric> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeySetNamedGeneric) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_310(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeySetPendingMessage, HashKeySetPendingMessage> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeySetPendingMessage) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_311(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeySetPrototypeHas, HashKeySetPrototypeHas> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeySetPrototypeHas) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_312(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeySmiConstant, HashKeySmiConstant> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeySmiConstant) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_313(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeySmiToString, HashKeySmiToString> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeySmiToString) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_314(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreContextSlotWithWriteBarrier, HashKeyStoreContextSlotWithWriteBarrier> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreContextSlotWithWriteBarrier) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_315(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreDoubleConstantTypedArrayElement, HashKeyStoreDoubleConstantTypedArrayElement>
    for FunctionRef_4
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreDoubleConstantTypedArrayElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_316(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreDoubleDataViewElement, HashKeyStoreDoubleDataViewElement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreDoubleDataViewElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_317(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreDoubleTypedArrayElement, HashKeyStoreDoubleTypedArrayElement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreDoubleTypedArrayElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_318(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreFixedArrayElementNoWriteBarrier, HashKeyStoreFixedArrayElementNoWriteBarrier>
    for FunctionRef_4
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreFixedArrayElementNoWriteBarrier) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_319(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreFixedArrayElementWithWriteBarrier, HashKeyStoreFixedArrayElementWithWriteBarrier>
    for FunctionRef_4
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreFixedArrayElementWithWriteBarrier) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_320(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreFixedDoubleArrayElement, HashKeyStoreFixedDoubleArrayElement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreFixedDoubleArrayElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_321(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreFixedDoubleArrayHole, HashKeyStoreFixedDoubleArrayHole> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreFixedDoubleArrayHole) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_322(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreFixedHoleyDoubleArrayElement, HashKeyStoreFixedHoleyDoubleArrayElement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreFixedHoleyDoubleArrayElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_323(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreFloat64, HashKeyStoreFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_324(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreFloat64ContextCell, HashKeyStoreFloat64ContextCell> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreFloat64ContextCell) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_325(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreGlobal, HashKeyStoreGlobal> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreGlobal) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_326(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreInArrayLiteralGeneric, HashKeyStoreInArrayLiteralGeneric> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreInArrayLiteralGeneric) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_327(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreInt32, HashKeyStoreInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_328(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreInt32ContextCell, HashKeyStoreInt32ContextCell> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreInt32ContextCell) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_329(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreInt32DataViewElement, HashKeyStoreInt32DataViewElement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreInt32DataViewElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_330(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreIntConstantTypedArrayElement, HashKeyStoreIntConstantTypedArrayElement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreIntConstantTypedArrayElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_331(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreIntTypedArrayElement, HashKeyStoreIntTypedArrayElement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreIntTypedArrayElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_332(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreMap, HashKeyStoreMap> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreMap) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_333(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreSmiContextCell, HashKeyStoreSmiContextCell> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreSmiContextCell) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_334(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreTaggedFieldNoWriteBarrier, HashKeyStoreTaggedFieldNoWriteBarrier> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreTaggedFieldNoWriteBarrier) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_335(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreTaggedFieldWithWriteBarrier, HashKeyStoreTaggedFieldWithWriteBarrier> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreTaggedFieldWithWriteBarrier) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_336(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStoreTrustedPointerFieldWithWriteBarrier, HashKeyStoreTrustedPointerFieldWithWriteBarrier>
    for FunctionRef_4
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStoreTrustedPointerFieldWithWriteBarrier) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_337(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStringAt, HashKeyStringAt> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStringAt) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_338(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStringConcat, HashKeyStringConcat> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStringConcat) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_339(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStringEqual, HashKeyStringEqual> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStringEqual) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_340(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStringIndexOf, HashKeyStringIndexOf> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStringIndexOf) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_341(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStringLength, HashKeyStringLength> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStringLength) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_342(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStringLocaleCompareIntl, HashKeyStringLocaleCompareIntl> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStringLocaleCompareIntl) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_343(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStringSlice, HashKeyStringSlice> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStringSlice) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_344(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStringSubstring, HashKeyStringSubstring> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStringSubstring) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_345(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeySwitch, HashKeySwitch> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeySwitch) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_346(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTaggedCountLeadingZeros, HashKeyTaggedCountLeadingZeros> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTaggedCountLeadingZeros) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_347(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTaggedEqual, HashKeyTaggedEqual> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTaggedEqual) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_348(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTaggedIndexConstant, HashKeyTaggedIndexConstant> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTaggedIndexConstant) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_349(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTaggedNotEqual, HashKeyTaggedNotEqual> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTaggedNotEqual) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_350(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTestInstanceOf, HashKeyTestInstanceOf> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTestInstanceOf) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_351(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTestTypeOf, HashKeyTestTypeOf> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTestTypeOf) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_352(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTestUndetectable, HashKeyTestUndetectable> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTestUndetectable) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_353(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyThrow, HashKeyThrow> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyThrow) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_354(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyThrowIfNotCallable, HashKeyThrowIfNotCallable> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyThrowIfNotCallable) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_355(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyThrowIfNotSuperConstructor, HashKeyThrowIfNotSuperConstructor> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyThrowIfNotSuperConstructor) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_356(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyThrowReferenceErrorIfTdzHole, HashKeyThrowReferenceErrorIfTdzHole> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyThrowReferenceErrorIfTdzHole) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_357(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyThrowSuperAlreadyCalledIfNotTdzHole, HashKeyThrowSuperAlreadyCalledIfNotTdzHole>
    for FunctionRef_4
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyThrowSuperAlreadyCalledIfNotTdzHole) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_358(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyThrowSuperNotCalledIfTdzHole, HashKeyThrowSuperNotCalledIfTdzHole> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyThrowSuperNotCalledIfTdzHole) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_359(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyToBoolean, HashKeyToBoolean> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyToBoolean) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_360(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyToBooleanLogicalNot, HashKeyToBooleanLogicalNot> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyToBooleanLogicalNot) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_361(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyToName, HashKeyToName> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyToName) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_362(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyToNumberOrNumeric, HashKeyToNumberOrNumeric> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyToNumberOrNumeric) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_363(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyToObject, HashKeyToObject> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyToObject) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_364(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyToString, HashKeyToString> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyToString) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_365(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTransitionAndStoreArrayElement, HashKeyTransitionAndStoreArrayElement> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTransitionAndStoreArrayElement) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_366(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTransitionElementsKind, HashKeyTransitionElementsKind> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTransitionElementsKind) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_367(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTransitionElementsKindOrCheckMap, HashKeyTransitionElementsKindOrCheckMap> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTransitionElementsKindOrCheckMap) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_368(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTrap, HashKeyTrap> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTrap) -> Self { FunctionRef_4::new_in_place_t_hash_eq_hash_369(p1, f) }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTruncateCheckedNumberAsSafeIntToInt32, HashKeyTruncateCheckedNumberAsSafeIntToInt32>
    for FunctionRef_4
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTruncateCheckedNumberAsSafeIntToInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_370(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTruncateCheckedNumberOrOddballToInt32, HashKeyTruncateCheckedNumberOrOddballToInt32>
    for FunctionRef_4
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTruncateCheckedNumberOrOddballToInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_371(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTruncateFloat64AsSafeIntToInt32, HashKeyTruncateFloat64AsSafeIntToInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTruncateFloat64AsSafeIntToInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_372(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTruncateFloat64ToInt32, HashKeyTruncateFloat64ToInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTruncateFloat64ToInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_373(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTruncateHoleyFloat64AsSafeIntToInt32, HashKeyTruncateHoleyFloat64AsSafeIntToInt32>
    for FunctionRef_4
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTruncateHoleyFloat64AsSafeIntToInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_374(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTruncateHoleyFloat64ToInt32, HashKeyTruncateHoleyFloat64ToInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTruncateHoleyFloat64ToInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_375(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTruncateUint32ToInt32, HashKeyTruncateUint32ToInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTruncateUint32ToInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_376(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTruncateUnsafeNumberAsSafeIntToInt32, HashKeyTruncateUnsafeNumberAsSafeIntToInt32>
    for FunctionRef_4
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTruncateUnsafeNumberAsSafeIntToInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_377(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTruncateUnsafeNumberOrOddballToInt32, HashKeyTruncateUnsafeNumberOrOddballToInt32>
    for FunctionRef_4
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTruncateUnsafeNumberOrOddballToInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_378(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTrustedConstant, HashKeyTrustedConstant> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTrustedConstant) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_379(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyTurbofanStaticAssert, HashKeyTurbofanStaticAssert> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyTurbofanStaticAssert) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_380(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyUint32Constant, HashKeyUint32Constant> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUint32Constant) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_381(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyUint32ToNumber, HashKeyUint32ToNumber> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUint32ToNumber) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_382(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyUint32ToUint8Clamped, HashKeyUint32ToUint8Clamped> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUint32ToUint8Clamped) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_383(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyUnsafeFloat64ToHoleyFloat64, HashKeyUnsafeFloat64ToHoleyFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUnsafeFloat64ToHoleyFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_384(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyUnsafeFloat64ToInt32, HashKeyUnsafeFloat64ToInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUnsafeFloat64ToInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_385(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyUnsafeHoleyFloat64ToFloat64, HashKeyUnsafeHoleyFloat64ToFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUnsafeHoleyFloat64ToFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_386(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyUnsafeHoleyFloat64ToInt32, HashKeyUnsafeHoleyFloat64ToInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUnsafeHoleyFloat64ToInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_387(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyUnsafeInt32ToUint32, HashKeyUnsafeInt32ToUint32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUnsafeInt32ToUint32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_388(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyUnsafeNumberOrOddballToFloat64, HashKeyUnsafeNumberOrOddballToFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUnsafeNumberOrOddballToFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_389(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyUnsafeNumberOrOddballToHoleyFloat64, HashKeyUnsafeNumberOrOddballToHoleyFloat64>
    for FunctionRef_4
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUnsafeNumberOrOddballToHoleyFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_390(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyUnsafeNumberToFloat64, HashKeyUnsafeNumberToFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUnsafeNumberToFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_391(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyUnsafeSmiTagFloat64, HashKeyUnsafeSmiTagFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUnsafeSmiTagFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_392(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyUnsafeSmiTagHoleyFloat64, HashKeyUnsafeSmiTagHoleyFloat64> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUnsafeSmiTagHoleyFloat64) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_393(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyUnsafeSmiTagInt32, HashKeyUnsafeSmiTagInt32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUnsafeSmiTagInt32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_394(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyUnsafeSmiTagIntPtr, HashKeyUnsafeSmiTagIntPtr> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUnsafeSmiTagIntPtr) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_395(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyUnsafeSmiTagUint32, HashKeyUnsafeSmiTagUint32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUnsafeSmiTagUint32) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_396(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyUnsafeSmiUntag, HashKeyUnsafeSmiUntag> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUnsafeSmiUntag) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_397(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyUnwrapStringWrapper, HashKeyUnwrapStringWrapper> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUnwrapStringWrapper) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_398(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyUpdateJSArrayLength, HashKeyUpdateJSArrayLength> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUpdateJSArrayLength) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_399(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyVirtualObject, HashKeyVirtualObject> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyVirtualObject) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_400(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyWeakMapPrototypeGet, HashKeyWeakMapPrototypeGet> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyWeakMapPrototypeGet) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_401(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyPhi, HashKeyPhi> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyPhi) -> Self { FunctionRef_4::new_in_place_t_hash_eq_hash_402(p1, f) }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyPhi_2, HashKeyPhi_2> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyPhi_2) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_403(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyValueNode, HashKeyValueNode> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyValueNode) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_404(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyVirtualObject_2, HashKeyVirtualObject_2> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyVirtualObject_2) -> Self {
        FunctionRef_4::new_in_place_t_hash_eq_hash_405(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStringView, HashKeyStringView> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStringView) -> Self {
        FunctionRef_4::new_in_place_t_string_hash(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut HashKeyFastTypeIdType, HashKeyFastTypeIdType> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyFastTypeIdType) -> Self {
        FunctionRef_4::new_in_place_t_fast_type_id_type(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut HashKeyStringDictionaryEntry, HashKeyStringDictionaryEntry> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStringDictionaryEntry) -> Self {
        FunctionRef_4::new_in_place_t_string_2(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut HashKeyI32VectorDictionaryEntry, HashKeyI32VectorDictionaryEntry> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyI32VectorDictionaryEntry) -> Self {
        FunctionRef_4::new_in_place_t_i32_vector_dictionary_entry_hash_hash_key(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut HashKeyU8VectorDictionaryEntry, HashKeyU8VectorDictionaryEntry> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyU8VectorDictionaryEntry) -> Self {
        FunctionRef_4::new_in_place_t_u8_vector_dictionary_entry_hash_hash_key(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut HashKeyU16VectorDictionaryEntry, HashKeyU16VectorDictionaryEntry> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyU16VectorDictionaryEntry) -> Self {
        FunctionRef_4::new_in_place_t_u16_vector_dictionary_entry_hash_hash_key(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyI32I32, HashKeyI32I32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyI32I32) -> Self {
        FunctionRef_4::new_in_place_t_i32_hash_hash_key(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyOpIndexPair, HashKeyOpIndexPair> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyOpIndexPair) -> Self {
        FunctionRef_4::new_in_place_t_op_index_pair_hash_hash_key(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut HashKeyI8, HashKeyI8> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyI8) -> Self { FunctionRef_4::new_in_place_t_u8_hash_hash_key(p1, f) }
}

#[cfg(feature = "unittests")]
impl New<*mut HashKeyU8, HashKeyU8> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyU8) -> Self { FunctionRef_4::new_in_place_t_u8_hash_hash_key_2(p1, f) }
}

#[cfg(feature = "unittests")]
impl New<*mut HashKeyI32U32, HashKeyI32U32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyI32U32) -> Self { FunctionRef_4::new_in_place_t_u32(p1, f) }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyU32, HashKeyU32> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyU32) -> Self { FunctionRef_4::new_in_place_t_u32_2(p1, f) }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyUsize, HashKeyUsize> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUsize) -> Self {
        FunctionRef_4::new_in_place_t_usize_hash_hash_key(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut HashKeyU16, HashKeyU16> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyU16) -> Self { FunctionRef_4::new_in_place_t_u16_hash_hash_key(p1, f) }
}

#[cfg(feature = "unittests")]
impl New<*mut HashKeySnapshotScopeId, HashKeySnapshotScopeId> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeySnapshotScopeId) -> Self {
        FunctionRef_4::new_in_place_t_snapshot_scope_id(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyWasmCodePointer, HashKeyWasmCodePointer> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyWasmCodePointer) -> Self {
        FunctionRef_4::new_in_place_t_wasm_code_pointer(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBlockIndex, HashKeyBlockIndex> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBlockIndex) -> Self {
        FunctionRef_4::new_in_place_t_block_index(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyMemoryAddress, HashKeyMemoryAddress> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyMemoryAddress) -> Self {
        FunctionRef_4::new_in_place_t_memory_address(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyOpIndex, HashKeyOpIndex> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyOpIndex) -> Self {
        FunctionRef_4::new_in_place_t_op_index_hash_hash_key(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStringV, HashKeyStringV> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStringV) -> Self { FunctionRef_4::new_in_place_t_string(p1, f) }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyNone, HashKeyNone> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyNone) -> Self { FunctionRef_4::new_in_place_t_none(p1, f) }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyObjectField, HashKeyObjectField> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyObjectField) -> Self {
        FunctionRef_4::new_in_place_t_object_field(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut HashKeyDFAStateStateHash, HashKeyDFAStateStateHash> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyDFAStateStateHash) -> Self {
        FunctionRef_4::new_in_place_t_state_hash(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut HashKeyPrefilter, HashKeyPrefilter> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyPrefilter) -> Self {
        FunctionRef_4::new_in_place_t_prefilter_hash(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyBasePage, HashKeyBasePage> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyBasePage) -> Self { FunctionRef_4::new_in_place_t_base_page(p1, f) }
}

#[cfg(feature = "torque_base")]
impl New<*mut HashKeyUsizePair, HashKeyUsizePair> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyUsizePair) -> Self {
        FunctionRef_4::new_in_place_t_usize_pair_hash_hash_key(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyMutablePage, HashKeyMutablePage> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyMutablePage) -> Self {
        FunctionRef_4::new_in_place_t_mutable_page(p1, f)
    }
}

#[cfg(feature = "torque_base")]
impl New<*mut HashKeyItem, HashKeyItem> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyItem) -> Self { FunctionRef_4::new_in_place_t_item(p1, f) }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCppGCManagedBase, HashKeyCppGCManagedBase> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCppGCManagedBase) -> Self {
        FunctionRef_4::new_in_place_t_object_hasher(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyCppHeapExternalObject, HashKeyCppHeapExternalObject> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyCppHeapExternalObject) -> Self {
        FunctionRef_4::new_in_place_t_object_hasher_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyExternalString, HashKeyExternalString> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyExternalString) -> Self {
        FunctionRef_4::new_in_place_t_object_hasher_3(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyHeapObject, HashKeyHeapObject> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyHeapObject) -> Self {
        FunctionRef_4::new_in_place_t_object_hasher_4(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyJSObject, HashKeyJSObject> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyJSObject) -> Self {
        FunctionRef_4::new_in_place_t_object_hasher_5(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashKeyStringTagged, HashKeyStringTagged> for FunctionRef_4 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashKeyStringTagged) -> Self {
        FunctionRef_4::new_in_place_t_object_hasher_6(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderTryReduceReflectGetClosure, *const MaglevGraphBuilderTryReduceReflectGetClosure>
    for FunctionRef_6
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceReflectGetClosure) -> Self {
        FunctionRef_6::new_in_place_t_try_reduce_reflect_get_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderTryReduceReflectHasClosure, *const MaglevGraphBuilderTryReduceReflectHasClosure>
    for FunctionRef_6
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceReflectHasClosure) -> Self {
        FunctionRef_6::new_in_place_t_try_reduce_reflect_has_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_2,
        *const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_2,
    > for FunctionRef_6
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_2,
    ) -> Self {
        FunctionRef_6::new_in_place_t_build_check_internalized_string_value_or_by_reference_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_3,
        *const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_3,
    > for FunctionRef_6
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_3,
    ) -> Self {
        FunctionRef_6::new_in_place_t_try_reduce_function_prototype_apply_call_with_receiver_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure,
        *const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure,
    > for FunctionRef_6
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure) -> Self {
        FunctionRef_6::new_in_place_t_try_reduce_construct_array_constructor_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::MappedArguments as u8 }>,
        *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::MappedArguments as u8 }>,
    > for FunctionRef_6
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::MappedArguments as u8 }>,
    ) -> Self {
        FunctionRef_6::new_in_place_t_build_virtual_arguments_object_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::UnmappedArguments as u8 }>,
        *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::UnmappedArguments as u8 }>,
    > for FunctionRef_6
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<
            { CreateArgumentsType::UnmappedArguments as u8 },
        >,
    ) -> Self {
        FunctionRef_6::new_in_place_t_build_virtual_arguments_object_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::RestParameter as u8 }>,
        *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::RestParameter as u8 }>,
    > for FunctionRef_6
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::RestParameter as u8 }>,
    ) -> Self {
        FunctionRef_6::new_in_place_t_build_virtual_arguments_object_closure_3(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderTryReduceGetIteratorClosure_5, *const MaglevGraphBuilderTryReduceGetIteratorClosure_5>
    for FunctionRef_6
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceGetIteratorClosure_5) -> Self {
        FunctionRef_6::new_in_place_t_try_reduce_get_iterator_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderTryReduceGetIteratorClosure_6, *const MaglevGraphBuilderTryReduceGetIteratorClosure_6>
    for FunctionRef_6
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceGetIteratorClosure_6) -> Self {
        FunctionRef_6::new_in_place_t_try_reduce_get_iterator_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const TryReduceArrayIteratorForOfNextClosure_2, *const TryReduceArrayIteratorForOfNextClosure_2>
    for FunctionRef_6
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const TryReduceArrayIteratorForOfNextClosure_2) -> Self {
        FunctionRef_6::new_in_place_t_try_reduce_array_iterator_for_of_next_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const BuildForOfNextFallbackClosure_2, *const BuildForOfNextFallbackClosure_2> for FunctionRef_6 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const BuildForOfNextFallbackClosure_2) -> Self {
        FunctionRef_6::new_in_place_t_build_for_of_next_fallback_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildNewConsStringClosure_4,
        *const MaglevGraphBuilderTryBuildNewConsStringClosure_4,
    > for FunctionRef_6
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildNewConsStringClosure_4) -> Self {
        FunctionRef_6::new_in_place_t_try_build_new_cons_string_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildNewConsStringClosure_6,
        *const MaglevGraphBuilderTryBuildNewConsStringClosure_6,
    > for FunctionRef_6
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildNewConsStringClosure_6) -> Self {
        FunctionRef_6::new_in_place_t_try_build_new_cons_string_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure,
        *const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure,
    > for FunctionRef_6
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure) -> Self {
        FunctionRef_6::new_in_place_t_try_reduce_type_of_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildElementAccessOnStringClosure_3,
        *const MaglevGraphBuilderTryBuildElementAccessOnStringClosure_3,
    > for FunctionRef_6
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildElementAccessOnStringClosure_3) -> Self {
        FunctionRef_6::new_in_place_t_try_build_element_access_on_string_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_3,
        *const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_3,
    > for FunctionRef_6
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_3) -> Self {
        FunctionRef_6::new_in_place_t_try_build_element_access_on_typed_array_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_3,
        *const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_3,
    > for FunctionRef_6
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_3) -> Self {
        FunctionRef_6::new_in_place_t_build_element_load_on_js_array_or_js_object_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure<*mut VisitGetNamedPropertyFromSuperClosure>,
        *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure<*mut VisitGetNamedPropertyFromSuperClosure>,
    > for FunctionRef_6
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure<*mut VisitGetNamedPropertyFromSuperClosure>,
    ) -> Self {
        FunctionRef_6::new_in_place_t_try_build_proxy_property_access_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure<*mut TryBuildLoadNamedPropertyClosure>,
        *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure<*mut TryBuildLoadNamedPropertyClosure>,
    > for FunctionRef_6
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure<*mut TryBuildLoadNamedPropertyClosure>,
    ) -> Self {
        FunctionRef_6::new_in_place_t_try_build_proxy_property_access_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure<*mut BuildGetKeyedPropertyClosure>,
        *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure<*mut BuildGetKeyedPropertyClosure>,
    > for FunctionRef_6
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure<*mut BuildGetKeyedPropertyClosure>,
    ) -> Self {
        FunctionRef_6::new_in_place_t_try_build_proxy_property_access_closure_3(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryReduceArrayForEachClosure_2,
        *const MaglevGraphBuilderTryReduceArrayForEachClosure_2,
    > for FunctionRef_7
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceArrayForEachClosure_2) -> Self {
        FunctionRef_7::new_in_place_t_try_reduce_array_for_each_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderTryReduceArrayMapClosure_4, *const MaglevGraphBuilderTryReduceArrayMapClosure_4>
    for FunctionRef_7
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceArrayMapClosure_4) -> Self {
        FunctionRef_7::new_in_place_t_try_reduce_array_map_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderTryReduceArrayForEachClosure, *const MaglevGraphBuilderTryReduceArrayForEachClosure>
    for FunctionRef_8
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceArrayForEachClosure) -> Self {
        FunctionRef_8::new_in_place_t_try_reduce_array_for_each_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderTryReduceArrayMapClosure_3, *const MaglevGraphBuilderTryReduceArrayMapClosure_3>
    for FunctionRef_8
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceArrayMapClosure_3) -> Self {
        FunctionRef_8::new_in_place_t_try_reduce_array_map_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderTryReduceReflectGetClosure_2, *const MaglevGraphBuilderTryReduceReflectGetClosure_2>
    for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceReflectGetClosure_2) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_reflect_get_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderTryReduceReflectGetClosure_3, *const MaglevGraphBuilderTryReduceReflectGetClosure_3>
    for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceReflectGetClosure_3) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_reflect_get_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderTryReduceReflectHasClosure_2, *const MaglevGraphBuilderTryReduceReflectHasClosure_2>
    for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceReflectHasClosure_2) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_reflect_has_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderTryReduceReflectHasClosure_3, *const MaglevGraphBuilderTryReduceReflectHasClosure_3>
    for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceReflectHasClosure_3) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_reflect_has_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure,
        *const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_check_internalized_string_value_or_by_reference_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_3,
        *const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_3,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_3,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_check_internalized_string_value_or_by_reference_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure,
        *const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_function_prototype_apply_call_with_receiver_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_2,
        *const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_2,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_2,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_function_prototype_apply_call_with_receiver_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_2,
        *const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_2,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_2) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_construct_array_constructor_closure(
            p1, f,
        )
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_3,
        *const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_3,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_3) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_construct_array_constructor_closure_2(
            p1, f,
        )
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::UnmappedArguments as u8 }>,
        *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::UnmappedArguments as u8 }>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<
            { CreateArgumentsType::UnmappedArguments as u8 },
        >,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_virtual_arguments_object_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::RestParameter as u8 }>,
        *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::RestParameter as u8 }>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::RestParameter as u8 }>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_virtual_arguments_object_closure_3(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::MappedArguments as u8 }>,
        *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::MappedArguments as u8 }>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<
            { CreateArgumentsType::MappedArguments as u8 },
        >,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_virtual_arguments_object_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::MappedArguments as u8 }>,
        *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::MappedArguments as u8 }>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<
            { CreateArgumentsType::MappedArguments as u8 },
        >,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_virtual_arguments_object_closure_4(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::RestParameter as u8 }>,
        *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::RestParameter as u8 }>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::RestParameter as u8 }>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_virtual_arguments_object_closure_6(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::UnmappedArguments as u8 }>,
        *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::UnmappedArguments as u8 }>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<
            { CreateArgumentsType::UnmappedArguments as u8 },
        >,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_virtual_arguments_object_closure_5(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderTryReduceGetIteratorClosure_3, *const MaglevGraphBuilderTryReduceGetIteratorClosure_3>
    for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceGetIteratorClosure_3) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_get_iterator_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderTryReduceGetIteratorClosure, *const MaglevGraphBuilderTryReduceGetIteratorClosure>
    for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceGetIteratorClosure) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_get_iterator_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderTryReduceGetIteratorClosure_4, *const MaglevGraphBuilderTryReduceGetIteratorClosure_4>
    for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceGetIteratorClosure_4) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_get_iterator_closure_3(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderTryReduceGetIteratorClosure_2, *const MaglevGraphBuilderTryReduceGetIteratorClosure_2>
    for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceGetIteratorClosure_2) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_get_iterator_closure_4(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const TryReduceArrayIteratorForOfNextClosure_3, *const TryReduceArrayIteratorForOfNextClosure_3>
    for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const TryReduceArrayIteratorForOfNextClosure_3) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_iterator_for_of_next_closure_2(
            p1, f,
        )
    }
}

#[cfg(feature = "v8")]
impl New<*const TryReduceArrayIteratorForOfNextClosure, *const TryReduceArrayIteratorForOfNextClosure>
    for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const TryReduceArrayIteratorForOfNextClosure) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_iterator_for_of_next_closure(
            p1, f,
        )
    }
}

#[cfg(feature = "v8")]
impl New<*const BuildForOfNextFallbackClosure, *const BuildForOfNextFallbackClosure>
    for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const BuildForOfNextFallbackClosure) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_for_of_next_fallback_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const BuildForOfNextFallbackClosure_3, *const BuildForOfNextFallbackClosure_3>
    for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const BuildForOfNextFallbackClosure_3) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_for_of_next_fallback_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderTryBuildNewConsStringClosure, *const MaglevGraphBuilderTryBuildNewConsStringClosure>
    for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildNewConsStringClosure) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_new_cons_string_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildNewConsStringClosure_5,
        *const MaglevGraphBuilderTryBuildNewConsStringClosure_5,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildNewConsStringClosure_5) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_new_cons_string_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildNewConsStringClosure_2,
        *const MaglevGraphBuilderTryBuildNewConsStringClosure_2,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildNewConsStringClosure_2) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_new_cons_string_closure_3(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildNewConsStringClosure_3,
        *const MaglevGraphBuilderTryBuildNewConsStringClosure_3,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildNewConsStringClosure_3) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_new_cons_string_closure_4(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2,
        *const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_type_of_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3,
        *const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_type_of_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderTryBuildNamedAccessClosureFn, *const MaglevGraphBuilderTryBuildNamedAccessClosureFn>
    for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildNamedAccessClosureFn) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_named_access_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildNamedAccessClosure<*mut VisitGetPrivateFieldClosure>,
        *const MaglevGraphBuilderTryBuildNamedAccessClosure<*mut VisitGetPrivateFieldClosure>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildNamedAccessClosure<*mut VisitGetPrivateFieldClosure>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_named_access_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildNamedAccessClosure<*mut VisitSetNamedPropertyClosure>,
        *const MaglevGraphBuilderTryBuildNamedAccessClosure<*mut VisitSetNamedPropertyClosure>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildNamedAccessClosure<*mut VisitSetNamedPropertyClosure>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_named_access_closure_3(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildNamedAccessClosure<*mut TryBuildLoadNamedPropertyClosure>,
        *const MaglevGraphBuilderTryBuildNamedAccessClosure<*mut TryBuildLoadNamedPropertyClosure>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildNamedAccessClosure<*mut TryBuildLoadNamedPropertyClosure>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_named_access_closure_6(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildNamedAccessClosure<*mut VisitDefineNamedOwnPropertyHelperClosure>,
        *const MaglevGraphBuilderTryBuildNamedAccessClosure<*mut VisitDefineNamedOwnPropertyHelperClosure>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildNamedAccessClosure<*mut VisitDefineNamedOwnPropertyHelperClosure>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_named_access_closure_5(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildNamedAccessClosure<*mut BuildGetKeyedPropertyClosure>,
        *const MaglevGraphBuilderTryBuildNamedAccessClosure<*mut BuildGetKeyedPropertyClosure>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildNamedAccessClosure<*mut BuildGetKeyedPropertyClosure>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_named_access_closure_7(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildNamedAccessClosure<*mut VisitGetNamedPropertyFromSuperClosure>,
        *const MaglevGraphBuilderTryBuildNamedAccessClosure<*mut VisitGetNamedPropertyFromSuperClosure>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildNamedAccessClosure<*mut VisitGetNamedPropertyFromSuperClosure>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_named_access_closure_4(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildElementAccessOnStringClosure_2,
        *const MaglevGraphBuilderTryBuildElementAccessOnStringClosure_2,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildElementAccessOnStringClosure_2) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_element_access_on_string_closure(
            p1, f,
        )
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildElementAccessOnStringClosure,
        *const MaglevGraphBuilderTryBuildElementAccessOnStringClosure,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildElementAccessOnStringClosure) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_element_access_on_string_closure_2(
            p1, f,
        )
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_2,
        *const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_2,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_2) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_element_access_on_typed_array_closure(
            p1, f,
        )
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure,
        *const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_element_access_on_typed_array_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_2,
        *const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_2,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_2) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_element_load_on_js_array_or_js_object_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure,
        *const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_element_load_on_js_array_or_js_object_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2<*mut TryBuildLoadNamedPropertyClosure>,
        *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2<*mut TryBuildLoadNamedPropertyClosure>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2<*mut TryBuildLoadNamedPropertyClosure>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_proxy_property_access_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2<*mut VisitGetNamedPropertyFromSuperClosure>,
        *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2<*mut VisitGetNamedPropertyFromSuperClosure>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2<*mut VisitGetNamedPropertyFromSuperClosure>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_proxy_property_access_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2<*mut BuildGetKeyedPropertyClosure>,
        *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2<*mut BuildGetKeyedPropertyClosure>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2<*mut BuildGetKeyedPropertyClosure>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_proxy_property_access_closure_3(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3<*mut VisitGetNamedPropertyFromSuperClosure>,
        *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3<*mut VisitGetNamedPropertyFromSuperClosure>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3<*mut VisitGetNamedPropertyFromSuperClosure>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_proxy_property_access_closure_4(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3<*mut BuildGetKeyedPropertyClosure>,
        *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3<*mut BuildGetKeyedPropertyClosure>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3<*mut BuildGetKeyedPropertyClosure>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_proxy_property_access_closure_6(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3<*mut TryBuildLoadNamedPropertyClosure>,
        *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3<*mut TryBuildLoadNamedPropertyClosure>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3<*mut TryBuildLoadNamedPropertyClosure>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_build_proxy_property_access_closure_5(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const VisitSetPrivateFieldClosure, *const VisitSetPrivateFieldClosure>
    for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const VisitSetPrivateFieldClosure) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_visit_set_private_field_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const VisitSetKeyedPropertyClosure, *const VisitSetKeyedPropertyClosure>
    for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const VisitSetKeyedPropertyClosure) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_visit_set_keyed_property_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const VisitDefineKeyedOwnPropertyClosure, *const VisitDefineKeyedOwnPropertyClosure>
    for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const VisitDefineKeyedOwnPropertyClosure) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_visit_define_keyed_own_property_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIndexOfClosureMaglevGraphBuilder_2,
        *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIndexOfClosureMaglevGraphBuilder_2,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIndexOfClosureMaglevGraphBuilder_2,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_with_array_iteration_args_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIncludesClosureMaglevGraphBuilder_2,
        *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIncludesClosureMaglevGraphBuilder_2,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIncludesClosureMaglevGraphBuilder_2,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_with_array_iteration_args_closure_3(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIncludesClosureMaglevGraphOptimizer_2,
        *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIncludesClosureMaglevGraphOptimizer_2,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIncludesClosureMaglevGraphOptimizer_2,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_with_array_iteration_args_closure_8(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIndexOfClosureMaglevGraphOptimizer_2,
        *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIndexOfClosureMaglevGraphOptimizer_2,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIndexOfClosureMaglevGraphOptimizer_2,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_with_array_iteration_args_closure_6(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIndexOfClosureMaglevGraphOptimizer_3,
        *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIndexOfClosureMaglevGraphOptimizer_3,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIndexOfClosureMaglevGraphOptimizer_3,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_with_array_iteration_args_closure_5(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIncludesClosureMaglevGraphOptimizer_4,
        *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIncludesClosureMaglevGraphOptimizer_4,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIncludesClosureMaglevGraphOptimizer_4,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_with_array_iteration_args_closure_7(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIncludesClosureMaglevGraphBuilder_4,
        *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIncludesClosureMaglevGraphBuilder_4,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIncludesClosureMaglevGraphBuilder_4,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_with_array_iteration_args_closure_4(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIndexOfClosureMaglevGraphBuilder_4,
        *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIndexOfClosureMaglevGraphBuilder_4,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryWithArrayIterationArgsClosureTryReduceArrayIndexOfClosureMaglevGraphBuilder_4,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_with_array_iteration_args_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
        *const MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_3(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphBuilder>,
        *const MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphBuilder>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphOptimizer>,
        *const MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphOptimizer>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_4(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphBuilder>,
        *const MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphBuilder>) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphBuilder>,
        *const MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphBuilder>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_5(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
        *const MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_6(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
        *const MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_8(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphBuilder>,
        *const MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphBuilder>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_7(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
        *const MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_10(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphBuilder>,
        *const MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphBuilder>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_9(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
        *const MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_12(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphBuilder>,
        *const MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphBuilder>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_array_prototype_at_closure_11(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildInt32MaxClosure<MaglevGraphBuilder>,
        *const MaglevReducerBuildInt32MaxClosure<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevReducerBuildInt32MaxClosure<MaglevGraphBuilder>) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_max_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildInt32MaxClosure<MaglevGraphOptimizer>,
        *const MaglevReducerBuildInt32MaxClosure<MaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevReducerBuildInt32MaxClosure<MaglevGraphOptimizer>) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_max_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildInt32MaxClosure_2<MaglevGraphBuilder>,
        *const MaglevReducerBuildInt32MaxClosure_2<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevReducerBuildInt32MaxClosure_2<MaglevGraphBuilder>) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_max_closure_3(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildInt32MaxClosure_2<MaglevGraphOptimizer>,
        *const MaglevReducerBuildInt32MaxClosure_2<MaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevReducerBuildInt32MaxClosure_2<MaglevGraphOptimizer>) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_max_closure_4(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildInt32MinClosure<MaglevGraphOptimizer>,
        *const MaglevReducerBuildInt32MinClosure<MaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevReducerBuildInt32MinClosure<MaglevGraphOptimizer>) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_min_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildInt32MinClosure<MaglevGraphBuilder>,
        *const MaglevReducerBuildInt32MinClosure<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevReducerBuildInt32MinClosure<MaglevGraphBuilder>) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_min_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildInt32MinClosure_2<MaglevGraphBuilder>,
        *const MaglevReducerBuildInt32MinClosure_2<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevReducerBuildInt32MinClosure_2<MaglevGraphBuilder>) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_min_closure_3(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildInt32MinClosure_2<MaglevGraphOptimizer>,
        *const MaglevReducerBuildInt32MinClosure_2<MaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevReducerBuildInt32MinClosure_2<MaglevGraphOptimizer>) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_min_closure_4(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildInt32SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
        *const MaglevReducerBuildInt32SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerBuildInt32SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_sign_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildInt32SignClosure_3<MaglevGraphBuilder>,
        *const MaglevReducerBuildInt32SignClosure_3<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevReducerBuildInt32SignClosure_3<MaglevGraphBuilder>) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_sign_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildInt32SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
        *const MaglevReducerBuildInt32SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerBuildInt32SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_sign_closure_4(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildInt32SignClosure_4<MaglevGraphBuilder>,
        *const MaglevReducerBuildInt32SignClosure_4<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevReducerBuildInt32SignClosure_4<MaglevGraphBuilder>) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_sign_closure_3(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildInt32SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
        *const MaglevReducerBuildInt32SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerBuildInt32SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_sign_closure_6(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildInt32SignClosure<MaglevGraphBuilder>,
        *const MaglevReducerBuildInt32SignClosure<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevReducerBuildInt32SignClosure<MaglevGraphBuilder>) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_sign_closure_5(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildInt32SignClosure_2<MaglevGraphBuilder>,
        *const MaglevReducerBuildInt32SignClosure_2<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevReducerBuildInt32SignClosure_2<MaglevGraphBuilder>) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_sign_closure_7(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildInt32SignClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
        *const MaglevReducerBuildInt32SignClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerBuildInt32SignClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_int32_sign_closure_8(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildFloat64SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
        *const MaglevReducerBuildFloat64SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerBuildFloat64SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_float64_sign_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildFloat64SignClosure_3<MaglevGraphBuilder>,
        *const MaglevReducerBuildFloat64SignClosure_3<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevReducerBuildFloat64SignClosure_3<MaglevGraphBuilder>) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_float64_sign_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildFloat64SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
        *const MaglevReducerBuildFloat64SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerBuildFloat64SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_float64_sign_closure_4(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildFloat64SignClosure_4<MaglevGraphBuilder>,
        *const MaglevReducerBuildFloat64SignClosure_4<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevReducerBuildFloat64SignClosure_4<MaglevGraphBuilder>) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_float64_sign_closure_3(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildFloat64SignClosure<MaglevGraphBuilder>,
        *const MaglevReducerBuildFloat64SignClosure<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevReducerBuildFloat64SignClosure<MaglevGraphBuilder>) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_float64_sign_closure_5(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildFloat64SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
        *const MaglevReducerBuildFloat64SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerBuildFloat64SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_float64_sign_closure_6(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildFloat64SignClosure_2<MaglevGraphOptimizer>,
        *const MaglevReducerBuildFloat64SignClosure_2<MaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevReducerBuildFloat64SignClosure_2<MaglevGraphOptimizer>) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_float64_sign_closure_8(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerBuildFloat64SignClosure_2<MaglevGraphBuilder>,
        *const MaglevReducerBuildFloat64SignClosure_2<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevReducerBuildFloat64SignClosure_2<MaglevGraphBuilder>) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_build_float64_sign_closure_7(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphBuilder>,
        *const MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphBuilder>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_char_at_closure(
            p1, f,
        )
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
        *const MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCharAtClosure<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_char_at_closure_2(
            p1, f,
        )
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
        *const MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCharAtClosure_2<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_char_at_closure_4(
            p1, f,
        )
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphBuilder>,
        *const MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphBuilder>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_char_at_closure_3(
            p1, f,
        )
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
        *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_char_code_at_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<MaglevGraphBuilder>,
        *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<MaglevGraphBuilder>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_char_code_at_closure(
            p1, f,
        )
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<MaglevGraphBuilder>,
        *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<MaglevGraphBuilder>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_char_code_at_closure_3(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
        *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_char_code_at_closure_4(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure<MaglevGraphBuilder>,
        *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure<MaglevGraphBuilder>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_code_point_at_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
        *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_code_point_at_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<MaglevGraphBuilder>,
        *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<MaglevGraphBuilder>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_code_point_at_closure_3(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
        *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_code_point_at_closure_4(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
        *const MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_slice_closure_2(
            p1, f,
        )
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphBuilder>,
        *const MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphBuilder>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_slice_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphBuilder>,
        *const MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphBuilder>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphBuilder>,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_slice_closure_3(
            p1, f,
        )
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
        *const MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    > for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeSliceClosure_2<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
    ) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_try_reduce_string_prototype_slice_closure_4(
            p1, f,
        )
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderClosure, *const MaglevGraphBuilderClosure>
    for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderClosure) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_maglev_graph_builder_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderClosure_2, *const MaglevGraphBuilderClosure_2>
    for FunctionRef<unsafe fn(usize) -> ReduceResult>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderClosure_2) -> Self {
        FunctionRef::<unsafe fn(usize) -> ReduceResult>::new_in_place_t_maglev_graph_builder_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderBuildCallKnownJSFunctionClosure,
        *const MaglevGraphBuilderBuildCallKnownJSFunctionClosure,
    > for FunctionRef_9
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderBuildCallKnownJSFunctionClosure) -> Self {
        FunctionRef_9::new_in_place_t_build_call_known_js_function_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const MaglevGraphBuilderBuildCallKnownJSFunctionClosure_2,
        *const MaglevGraphBuilderBuildCallKnownJSFunctionClosure_2,
    > for FunctionRef_9
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderBuildCallKnownJSFunctionClosure_2) -> Self {
        FunctionRef_9::new_in_place_t_build_call_known_js_function_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphOptimizerVisitCallClosure, *const MaglevGraphOptimizerVisitCallClosure> for FunctionRef_9 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphOptimizerVisitCallClosure) -> Self {
        FunctionRef_9::new_in_place_t_visit_call_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderTryReduceArrayMapClosure, *const MaglevGraphBuilderTryReduceArrayMapClosure>
    for FunctionRef_10
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceArrayMapClosure) -> Self {
        FunctionRef_10::new_in_place_t_try_reduce_array_map_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const MaglevGraphBuilderTryReduceArrayMapClosure_2, *const MaglevGraphBuilderTryReduceArrayMapClosure_2>
    for FunctionRef_11
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const MaglevGraphBuilderTryReduceArrayMapClosure_2) -> Self {
        FunctionRef_11::new_in_place_t_try_reduce_array_map_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const TryReduceCollectionIteratorPrototypeNextClosure, *const TryReduceCollectionIteratorPrototypeNextClosure>
    for FunctionRef_11
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const TryReduceCollectionIteratorPrototypeNextClosure) -> Self {
        FunctionRef_11::new_in_place_t_try_reduce_collection_iterator_prototype_next_closure(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut FuzzingBitGenInvokeMockClosure, *mut FuzzingBitGenInvokeMockClosure> for FunctionRef_12 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut FuzzingBitGenInvokeMockClosure) -> Self {
        FunctionRef_12::new_in_place_t_invoke_mock_closure_ref(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut RuntimePrintReportClosure, RuntimePrintReportClosure> for FunctionRef_13 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut RuntimePrintReportClosure) -> Self {
        FunctionRef_13::new_in_place_t_print_report_closure(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut RuntimePrintReportClosure_2, RuntimePrintReportClosure_2> for FunctionRef_13 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut RuntimePrintReportClosure_2) -> Self {
        FunctionRef_13::new_in_place_t_print_report_closure_2(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut AggregatePrinterPrintCorpusValueClosureYes, AggregatePrinterPrintCorpusValueClosureYes>
    for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureYes) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_6(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosureSimd128DomainSimd128Domain,
        AggregatePrinterPrintCorpusValueClosureSimd128DomainSimd128Domain,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureSimd128DomainSimd128Domain) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_8(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut AggregatePrinterPrintCorpusValueClosureI32SetTuple, AggregatePrinterPrintCorpusValueClosureI32SetTuple>
    for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureI32SetTuple) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_15(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut AggregatePrinterPrintCorpusValueClosureSimd128Array, AggregatePrinterPrintCorpusValueClosureSimd128Array>
    for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureSimd128Array) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_4(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosureI32VectorTuple,
        AggregatePrinterPrintCorpusValueClosureI32VectorTuple,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureI32VectorTuple) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_7(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosureI32InRangeImplSimd128,
        AggregatePrinterPrintCorpusValueClosureI32InRangeImplSimd128,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureI32InRangeImplSimd128) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_19(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosure_2<
            AggregateOfImplFieldTypeAggregateOfImpl,
            AggregateOfImplConstructorOfClosure,
        >,
        AggregatePrinterPrintCorpusValueClosure_2<
            AggregateOfImplFieldTypeAggregateOfImpl,
            AggregateOfImplConstructorOfClosure,
        >,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure_2<
            AggregateOfImplFieldTypeAggregateOfImpl,
            AggregateOfImplConstructorOfClosure,
        >,
    ) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_28(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosureSimd128DomainSimd128Array,
        AggregatePrinterPrintCorpusValueClosureSimd128DomainSimd128Array,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureSimd128DomainSimd128Array) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_5(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosure_2<
            AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
            SequenceContainerOfImplFieldType,
        >,
        AggregatePrinterPrintCorpusValueClosure_2<
            AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
            SequenceContainerOfImplFieldType,
        >,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure_2<
            AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
            SequenceContainerOfImplFieldType,
        >,
    ) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_29(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosureSimd128DomainFuzzBinopOp,
        AggregatePrinterPrintCorpusValueClosureSimd128DomainFuzzBinopOp,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureSimd128DomainFuzzBinopOp) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_20(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplWasmOpcode,
        AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplWasmOpcode,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplWasmOpcode,
    ) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_24(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosureU8VectorSequenceContainerOfImplI32,
        AggregatePrinterPrintCorpusValueClosureU8VectorSequenceContainerOfImplI32,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureU8VectorSequenceContainerOfImplI32,
    ) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_10(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosureU8VectorDomain,
        AggregatePrinterPrintCorpusValueClosureU8VectorDomain,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureU8VectorDomain) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_21(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModuleGraphSpec, AggregateOfImplSourceModuleSpec>,
        AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModuleGraphSpec, AggregateOfImplSourceModuleSpec>,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure_2<
            AggregateOfImplModuleGraphSpec,
            AggregateOfImplSourceModuleSpec,
        >,
    ) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_30(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut AggregatePrinterPrintCorpusValueClosureU16, AggregatePrinterPrintCorpusValueClosureU16>
    for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureU16) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_22(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut AggregatePrinterPrintCorpusValueClosureStringPair, AggregatePrinterPrintCorpusValueClosureStringPair>
    for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureStringPair) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_14(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModule, SequenceContainerOfImplModule>,
        AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModule, SequenceContainerOfImplModule>,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModule, SequenceContainerOfImplModule>,
    ) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_18(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosure_2<
            AggregateOfImplRecursionGroup,
            SequenceContainerOfImplRecursionGroup,
        >,
        AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplRecursionGroup, SequenceContainerOfImplRecursionGroup>,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure_2<
            AggregateOfImplRecursionGroup,
            SequenceContainerOfImplRecursionGroup,
        >,
    ) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_32(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut AggregatePrinterPrintCorpusValueClosureFloat32, AggregatePrinterPrintCorpusValueClosureFloat32>
    for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureFloat32) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_17(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode,
        AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_23(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplSimd128,
        AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplSimd128,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplSimd128,
    ) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_25(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplFn, MapImplValue>,
        AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplFn, MapImplValue>,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplFn, MapImplValue>,
    ) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_13(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut AggregatePrinterPrintCorpusValueClosureNo_3, AggregatePrinterPrintCorpusValueClosureNo_3>
    for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureNo_3) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosureU8VectorSequenceContainerOfImplBool,
        AggregatePrinterPrintCorpusValueClosureU8VectorSequenceContainerOfImplBool,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureU8VectorSequenceContainerOfImplBool,
    ) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_12(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<*mut AggregatePrinterPrintCorpusValueClosureU8InRangeImpl, AggregatePrinterPrintCorpusValueClosureU8InRangeImpl>
    for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureU8InRangeImpl) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_11(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut AggregatePrinterPrintCorpusValueClosureStringTuple, AggregatePrinterPrintCorpusValueClosureStringTuple>
    for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureStringTuple) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_9(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut AggregatePrinterPrintCorpusValueClosureFunctionType, AggregatePrinterPrintCorpusValueClosureFunctionType>
    for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureFunctionType) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_26(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosureI32ArbitraryImpl,
        AggregatePrinterPrintCorpusValueClosureI32ArbitraryImpl,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureI32ArbitraryImpl) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_2(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosure_2<
            AggregateOfImplStringArbitraryImplStringTuple,
            ArbitraryImplString,
        >,
        AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplStringArbitraryImplStringTuple, ArbitraryImplString>,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure_2<
            AggregateOfImplStringArbitraryImplStringTuple,
            ArbitraryImplString,
        >,
    ) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_3(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosureRecursionGroup,
        AggregatePrinterPrintCorpusValueClosureRecursionGroup,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureRecursionGroup) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_31(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut AggregatePrinterPrintCorpusValueClosureFieldType, AggregatePrinterPrintCorpusValueClosureFieldType>
    for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureFieldType) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_27(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl
    New<
        *mut AggregatePrinterPrintCorpusValueClosureWasmOpcodeTuple,
        AggregatePrinterPrintCorpusValueClosureWasmOpcodeTuple,
    > for FunctionRef_13
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut AggregatePrinterPrintCorpusValueClosureWasmOpcodeTuple) -> Self {
        FunctionRef_13::new_in_place_t_print_corpus_value_closure_16(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*mut HashtableFreeFunctionsAccessEraseIfClosure, HashtableFreeFunctionsAccessEraseIfClosure>
    for FunctionRef_14
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut HashtableFreeFunctionsAccessEraseIfClosure) -> Self {
        FunctionRef_14::new_in_place_t_erase_if_closure(p1, f)
    }
}

impl New<*const AssertHashEqConsistentImplClosure, *const AssertHashEqConsistentImplClosure> for FunctionRef_14 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const AssertHashEqConsistentImplClosure) -> Self {
        FunctionRef_14::new_in_place_t_assert_hash_eq_consistent_impl_closure(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut ListRegisteredTestsClosure, ListRegisteredTestsClosure> for FunctionRef<unsafe fn(usize, *mut FuzzTest)> {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut ListRegisteredTestsClosure) -> Self {
        FunctionRef::<unsafe fn(usize, *mut FuzzTest)>::new_in_place_t_list_registered_tests_closure(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut RunSpecifiedFuzzTestClosure, RunSpecifiedFuzzTestClosure>
    for FunctionRef<unsafe fn(usize, *mut FuzzTest)>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut RunSpecifiedFuzzTestClosure) -> Self {
        FunctionRef::<unsafe fn(usize, *mut FuzzTest)>::new_in_place_t_run_specified_fuzz_test_closure(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut RegisterFuzzTestsAsGoogleTestsClosure, RegisterFuzzTestsAsGoogleTestsClosure>
    for FunctionRef<unsafe fn(usize, *mut FuzzTest)>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut RegisterFuzzTestsAsGoogleTestsClosure) -> Self {
        FunctionRef::<unsafe fn(usize, *mut FuzzTest)>::new_in_place_t_register_fuzz_tests_as_google_tests_closure(
            p1, f,
        )
    }
}

#[cfg(feature = "unittests")]
impl New<*mut RunCommandClosure_2, RunCommandClosure_2> for FunctionRef_15 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut RunCommandClosure_2) -> Self {
        FunctionRef_15::new_in_place_t_run_command_closure(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut RunCommandClosure_3, RunCommandClosure_3> for FunctionRef_15 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut RunCommandClosure_3) -> Self {
        FunctionRef_15::new_in_place_t_run_command_closure_2(p1, f)
    }
}

impl New<*mut StatusRepToStringClosure, StatusRepToStringClosure> for FunctionRef_17 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut StatusRepToStringClosure) -> Self {
        FunctionRef_17::new_in_place_t_to_string_closure(p1, f)
    }
}

impl New<*mut SetCodeClosure, SetCodeClosure> for FunctionRef_17 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut SetCodeClosure) -> Self {
        FunctionRef_17::new_in_place_t_set_code_closure(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut SetMessageClosure, SetMessageClosure> for FunctionRef_17 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut SetMessageClosure) -> Self {
        FunctionRef_17::new_in_place_t_set_message_closure(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut TryReadCorpusFromFilesClosure, TryReadCorpusFromFilesClosure> for FunctionRef_18 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut TryReadCorpusFromFilesClosure) -> Self {
        FunctionRef_18::new_in_place_t_try_read_corpus_from_files_closure(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut PopulateFromSeedsClosure, PopulateFromSeedsClosure> for FunctionRef_18 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut PopulateFromSeedsClosure) -> Self {
        FunctionRef_18::new_in_place_t_populate_from_seeds_closure(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut ReadReproducerToMinimizeClosure, ReadReproducerToMinimizeClosure> for FunctionRef_18 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut ReadReproducerToMinimizeClosure) -> Self {
        FunctionRef_18::new_in_place_t_read_reproducer_to_minimize_closure(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut MinimizeCorpusIfInMinimizationModeClosure, MinimizeCorpusIfInMinimizationModeClosure> for FunctionRef_18 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut MinimizeCorpusIfInMinimizationModeClosure) -> Self {
        FunctionRef_18::new_in_place_t_minimize_corpus_if_in_minimization_mode_closure(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut __bind_front_t<*mut FuzzTestFuzzerImpl>, *mut __bind_front_t<*mut FuzzTestFuzzerImpl>>
    for FunctionRef_18
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut __bind_front_t<*mut FuzzTestFuzzerImpl>) -> Self {
        FunctionRef_18::new_in_place_t_member(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure,
        *const WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure,
    > for FunctionRef_19
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure) -> Self {
        FunctionRef_19::new_in_place_t_build_wasm_stack_entry_wrapper_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2,
        *const WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2,
    > for FunctionRef_19
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2) -> Self {
        FunctionRef_19::new_in_place_t_build_wasm_stack_entry_wrapper_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const IterateWasmFXRootsClosure, *const IterateWasmFXRootsClosure> for FunctionRef_19 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const IterateWasmFXRootsClosure) -> Self {
        FunctionRef_19::new_in_place_t_iterate_wasm_fx_roots_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const GetBufferSizeAndAlignmentForClosure<CanonicalValueType>,
        *const GetBufferSizeAndAlignmentForClosure<CanonicalValueType>,
    > for FunctionRef_19
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const GetBufferSizeAndAlignmentForClosure<CanonicalValueType>) -> Self {
        FunctionRef_19::new_in_place_t_get_buffer_size_and_alignment_for_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const GetBufferSizeAndAlignmentForClosure<ValueType>, *const GetBufferSizeAndAlignmentForClosure<ValueType>>
    for FunctionRef_19
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const GetBufferSizeAndAlignmentForClosure<ValueType>) -> Self {
        FunctionRef_19::new_in_place_t_get_buffer_size_and_alignment_for_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const ContBindClosure, *const ContBindClosure> for FunctionRef_19 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const ContBindClosure) -> Self {
        FunctionRef_19::new_in_place_t_cont_bind_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const UnpackResumeReturnsClosure, *const UnpackResumeReturnsClosure> for FunctionRef_19 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const UnpackResumeReturnsClosure) -> Self {
        FunctionRef_19::new_in_place_t_unpack_resume_returns_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const ResumeClosure, *const ResumeClosure> for FunctionRef_19 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const ResumeClosure) -> Self {
        FunctionRef_19::new_in_place_t_resume_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const ResumeHandlerClosure, *const ResumeHandlerClosure> for FunctionRef_19 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const ResumeHandlerClosure) -> Self {
        FunctionRef_19::new_in_place_t_resume_handler_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const TurboshaftGraphBuildingInterfaceSwitchClosure, *const TurboshaftGraphBuildingInterfaceSwitchClosure>
    for FunctionRef_19
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const TurboshaftGraphBuildingInterfaceSwitchClosure) -> Self {
        FunctionRef_19::new_in_place_t_switch_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const TurboshaftGraphBuildingInterfaceSuspendClosure, *const TurboshaftGraphBuildingInterfaceSuspendClosure>
    for FunctionRef_19
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const TurboshaftGraphBuildingInterfaceSuspendClosure) -> Self {
        FunctionRef_19::new_in_place_t_suspend_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const TurboshaftGraphBuildingInterfaceSuspendClosure_2,
        *const TurboshaftGraphBuildingInterfaceSuspendClosure_2,
    > for FunctionRef_19
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const TurboshaftGraphBuildingInterfaceSuspendClosure_2) -> Self {
        FunctionRef_19::new_in_place_t_suspend_closure_2(p1, f)
    }
}

#[cfg(feature = "v8")]
impl New<*const SkipUntilOneOfMasked3Closure, *const SkipUntilOneOfMasked3Closure> for FunctionRef_20 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const SkipUntilOneOfMasked3Closure) -> Self {
        FunctionRef_20::new_in_place_t_skip_until_one_of_masked3_closure(p1, f)
    }
}

#[cfg(feature = "v8")]
impl
    New<
        *const RegExpMacroAssemblerX64SkipUntilBitInTableClosure,
        *const RegExpMacroAssemblerX64SkipUntilBitInTableClosure,
    > for FunctionRef_20
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *const RegExpMacroAssemblerX64SkipUntilBitInTableClosure) -> Self {
        FunctionRef_20::new_in_place_t_skip_until_bit_in_table_closure(p1, f)
    }
}

#[cfg(feature = "unittests")]
impl New<*mut FuzzingBitGenInvokeMockClosure_2, FuzzingBitGenInvokeMockClosure_2> for FunctionRef_21 {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, f: *mut FuzzingBitGenInvokeMockClosure_2) -> Self {
        FunctionRef_21::new_in_place_t_invoke_mock_closure(p1, f)
    }
}
