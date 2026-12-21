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
// From third_party/abseil-cpp/absl/functional/internal/function_ref.h

use crate::lib::absl::functional::internal::function_ref;
use crate::lib::absl::functional::internal::function_ref::{
    VoidPtr, invoke_object_bool, invoke_object_js_function_ref, invoke_object_reduce_result,
    invoke_object_reduce_result_build_virtual_arguments_object_closure, invoke_object_void_void_ptr,
    invoke_object_with_2_args, invoke_object_with_arg,
};
use crate::lib::functional::invoke_4;
use crate::lib::string_view::string_view;
use crate::src::common::globals::CreateArgumentsType;
use crate::src::common::operation::Operation;
use crate::src::compiler::turboshaft::wasm_wrappers::{
    WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure,
    WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2,
};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::WaitUntilCompilationJobsDoneClosure;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::HashtableFreeFunctionsAccessEraseIfClosure;
use crate::src::execution::isolate::DeinitClosure;
use crate::src::heap::collection_barrier::AwaitCollectionBackgroundClosure;
use crate::src::heap::cppgc_internal::object_allocator::OutOfLineAllocateImplClosure;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::NewJSDispatchHandleClosure;
use crate::src::heap::heap::AllocateExternalBackingStoreClosure;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::{
    ExecuteBackgroundThreadWhileParkedClosure, ExecuteMainThreadWhileParkedClosure, ExecuteWhileParkedClosure,
    SleepInSafepointClosure,
};
use crate::src::heap::mutable_page::{HashMutablePage, MutablePage};
use crate::src::heap::parked_scope::{
    ParkedJoinClosure, ParkedMutexGuardClosure, ParkedMutexGuardIfClosure, ParkedWaitClosure,
};
use crate::src::heap::safepoint::{EnterGlobalSafepointScopeClosure, LockMutexClosure};
use crate::src::interpreter::interpreter::ExecuteJobImplClosure;
use crate::src::maglev::maglev_concurrent_dispatcher::AwaitCompileJobsClosure;
use crate::src::maglev::maglev_graph_builder::{
    BuildElementLoadOnJSArrayOrJSObjectClosure, MaglevGraphBuilder,
    MaglevGraphBuilderBuildVirtualArgumentsObjectClosure, MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2,
    MaglevGraphBuilderClosure, MaglevGraphBuilderClosure_2, MaglevGraphBuilderTryBuildNewConsStringClosure,
    MaglevGraphBuilderTryBuildNewConsStringClosure_2, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure,
    MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3,
    MaglevGraphBuilderTryReduceArrayForEachClosure, MaglevGraphBuilderTryReduceArrayForEachClosure_2,
    MaglevGraphBuilderTryReduceArrayMapClosure, MaglevGraphBuilderTryReduceArrayMapClosure_2,
    MaglevGraphBuilderTryReduceArrayMapClosure_3, MaglevGraphBuilderTryReduceArrayMapClosure_4,
    MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure,
    MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2,
    MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3, MaglevGraphBuilderVisitCompareOperationClosure,
    MaglevGraphBuilderVisitCompareOperationClosure_2, MaglevGraphBuilderVisitCompareOperationClosure_3,
    MaglevGraphBuilderVisitCompareOperationClosure_4, MaglevGraphBuilderVisitCompareOperationClosure_5,
    MaglevGraphBuilderVisitCompareOperationClosure_6, TryBuildElementAccessOnStringClosure,
    TryBuildElementAccessOnTypedArrayClosure, TryBuildNamedAccessClosure,
};
use crate::src::maglev::maglev_graph_optimizer::{MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer};
use crate::src::maglev::maglev_ir::{RootConstant, ValueNode};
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
use crate::src::objects::backing_store::{
    BackingStoreTryAllocateAndPartiallyCommitMemoryClosure, BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2,
};
use crate::src::objects::objects::ObjectHasher;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::parsing::parser::ParseOnBackgroundClosure;
use crate::src::runtime::runtime_test::RuntimeWaitUntilBlockedImplClosure;
use crate::src::snapshot::snapshot::SerializeDeserializeAndVerifyForTestingClosure;
use crate::src::wasm::stacks::GetBufferSizeAndAlignmentForClosure;
use crate::src::wasm::value_type::{CanonicalValueType, ValueType};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey, HashKeyAbort, HashKeyAllocateElementsArray, HashKeyAllocateOp, HashKeyAllocationBlock,
    HashKeyArgumentsElements, HashKeyArgumentsLength, HashKeyAssertInt32, HashKeyAssertPeeled,
    HashKeyAssertRangeFloat64, HashKeyAssertRangeInt32, HashKeyAssumeMap, HashKeyAssumeType, HashKeyAstRawString,
    HashKeyBasePage, HashKeyBasicBlock, HashKeyBigIntBinaryOperation, HashKeyBigIntCompare, HashKeyBigIntNegate,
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
    HashKeyHasInPrototypeChain, HashKeyHeapConstant, HashKeyHeapObjectHeader, HashKeyHoleyFloat64Constant,
    HashKeyHoleyFloat64IsUndefinedOrHole, HashKeyHoleyFloat64ToTagged, HashKeyI32I32, HashKeyIdentity,
    HashKeyInitialValue, HashKeyInlinedAllocation, HashKeyInstruction, HashKeyInt32AbsWithOverflow, HashKeyInt32Add,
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
    HashKeyTruncateUnsafeNumberOrOddballToInt32, HashKeyTrustedConstant, HashKeyTurbofanStaticAssert, HashKeyU32,
    HashKeyUint32Constant, HashKeyUint32ToNumber, HashKeyUint32ToUint8Clamped, HashKeyUnsafeFloat64ToHoleyFloat64,
    HashKeyUnsafeFloat64ToInt32, HashKeyUnsafeHoleyFloat64ToFloat64, HashKeyUnsafeHoleyFloat64ToInt32,
    HashKeyUnsafeInt32ToUint32, HashKeyUnsafeNumberOrOddballToFloat64, HashKeyUnsafeNumberOrOddballToHoleyFloat64,
    HashKeyUnsafeNumberToFloat64, HashKeyUnsafeSmiTagFloat64, HashKeyUnsafeSmiTagHoleyFloat64,
    HashKeyUnsafeSmiTagInt32, HashKeyUnsafeSmiTagIntPtr, HashKeyUnsafeSmiTagUint32, HashKeyUnsafeSmiUntag,
    HashKeyUnwrapStringWrapper, HashKeyUpdateJSArrayLength, HashKeyUsize, HashKeyValueNode, HashKeyValueNodePair,
    HashKeyVirtualObject, HashKeyVirtualObject_2, HashKeyWasmCodePointer, HashKeyWeakMapPrototypeGet,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::StringHash;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn invoke_object_plain_execute_background_thread_while_parked_closure(p0: usize) {
    invoke_object_void_void_ptr::<ExecuteBackgroundThreadWhileParkedClosure<ParseOnBackgroundClosure>>(rt::same_bytes(
        p0,
    ))
}

pub unsafe fn invoke_object_plain_execute_background_thread_while_parked_closure_2(p0: usize) {
    invoke_object_void_void_ptr::<ExecuteBackgroundThreadWhileParkedClosure<ExecuteJobImplClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure_3(p0: usize) {
    invoke_object_void_void_ptr::<ExecuteWhileParkedClosure<ParkedMutexGuardClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure_2(p0: usize) {
    invoke_object_void_void_ptr::<ExecuteWhileParkedClosure<ParkedWaitClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure_5(p0: usize) {
    invoke_object_void_void_ptr::<ExecuteWhileParkedClosure<ParkedJoinClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure_8(p0: usize) {
    invoke_object_void_void_ptr::<ExecuteWhileParkedClosure<AwaitCollectionBackgroundClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure(p0: usize) {
    invoke_object_void_void_ptr::<ExecuteWhileParkedClosure<EnterGlobalSafepointScopeClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure_4(p0: usize) {
    invoke_object_void_void_ptr::<ExecuteWhileParkedClosure<RuntimeWaitUntilBlockedImplClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure_7(p0: usize) {
    invoke_object_void_void_ptr::<ExecuteWhileParkedClosure<LockMutexClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure_6(p0: usize) {
    invoke_object_void_void_ptr::<ExecuteWhileParkedClosure<ParkedMutexGuardIfClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_3(p0: usize) {
    invoke_object_void_void_ptr::<ExecuteMainThreadWhileParkedClosure<AwaitCompileJobsClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_2(p0: usize) {
    invoke_object_void_void_ptr::<ExecuteMainThreadWhileParkedClosure<SerializeDeserializeAndVerifyForTestingClosure>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure(p0: usize) {
    invoke_object_void_void_ptr::<ExecuteMainThreadWhileParkedClosure<WaitUntilCompilationJobsDoneClosure>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_4(p0: usize) {
    invoke_object_void_void_ptr::<ExecuteMainThreadWhileParkedClosure<DeinitClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_sleep_in_safepoint_closure(p0: usize) {
    invoke_object_void_void_ptr::<SleepInSafepointClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_erase_if_closure(p0: usize, p1: *const ctrl_t, p2: *mut rt::c_void) {
    invoke_object_with_2_args::<Ptr<ctrl_t>, Ptr<rt::c_void>, HashtableFreeFunctionsAccessEraseIfClosure>(
        rt::same_bytes(p0),
        Ptr::new(p1),
        Ptr::new(p2),
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyHeapObjectHeader>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_2(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyHeapObjectHeader>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_3(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyAstRawString>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_4(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInstruction>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_5(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyAllocateOp>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_6(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyPackNode>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_7(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBasicBlock>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_8(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyNodeBase>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_9(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyHeapObjectHeader>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_10(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyIsolate>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_11(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyNormalPage>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_12(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBlock>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_13(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBasicBlock>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_14(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyDeoptFrame>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_15(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInlinedAllocation>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_16(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadTaggedField>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_17(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyAbort>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_18(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyAllocateElementsArray>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_19(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyAllocationBlock>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_20(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyArgumentsElements>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_21(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyArgumentsLength>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_22(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyAssertInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_23(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyAssertPeeled>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_24(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyAssertRangeFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_25(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyAssertRangeInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_26(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyAssumeMap>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_27(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyAssumeType>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_28(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBigIntBinaryOperation>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_29(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBigIntCompare>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_30(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBigIntNegate>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_31(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBranchIfFloat64Compare>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_32(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBranchIfFloat64IsHole>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_33(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBranchIfFloat64IsUndefinedOrHole>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_34(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBranchIfFloat64ToBooleanTrue>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_35(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBranchIfHoleyFloat64ToBooleanTrue>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_36(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBranchIfInt32BitwiseAndNonZero>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_37(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBranchIfInt32Compare>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_38(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBranchIfInt32ToBooleanTrue>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_39(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBranchIfIntPtrToBooleanTrue>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_40(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBranchIfJSReceiver>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_41(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBranchIfReferenceEqual>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_42(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBranchIfRootConstant>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_43(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBranchIfSmi>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_44(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBranchIfToBooleanTrue>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_45(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBranchIfTypedArrayBounds>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_46(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBranchIfUint32Compare>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_47(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBranchIfUndefinedOrNull>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_48(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBranchIfUndetectable>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_49(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBuiltinStringFromCharCode>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_50(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_51(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCall>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_52(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCallBuiltin>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_53(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCallForwardVarargs>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_54(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCallKnownApiFunction>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_55(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCallKnownBuiltin>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_56(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCallKnownJSFunction>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_57(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCallRuntime>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_58(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCallSelf>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_59(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCallWithArrayLike>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_60(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCallWithSpread>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_61(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyChangeFloat64ToHoleyFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_62(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyChangeInt32ToFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_63(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyChangeInt32ToHoleyFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_64(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyChangeIntPtrToFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_65(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyChangeUint32ToFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_66(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyChangeUint32ToHoleyFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_67(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckCacheIndicesNotCleared>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_68(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckConstructResult>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_69(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckDerivedConstructResult>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_70(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckDetectableCallable>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_71(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckDynamicValue>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_72(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckFloat64IsSmi>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_73(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckFloat64SameValue>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_74(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckHeapObject>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_75(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckHoleyFloat64IsSmi>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_76(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckHoleyFloat64NotHoleOrUndefined>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_77(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckHomomorphicMap>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_78(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckInstanceType>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_79(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckInt32Condition>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_80(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckInt32IsSmi>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_81(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckIntPtrIsSmi>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_82(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckJSDataViewBounds>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_83(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckJSReceiverOrNullOrUndefined>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_84(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckMaglevType>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_85(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckMaps>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_86(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckMapsWithAlreadyLoadedMap>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_87(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckMapsWithMigration>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_88(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckMapsWithMigrationAndDeopt>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_89(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckNotHole>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_90(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckNotUndefined>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_91(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckNumber>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_92(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckSmi>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_93(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckString>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_94(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckStringOrOddball>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_95(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckStringOrStringWrapper>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_96(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckSymbol>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_97(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckTypedArrayBounds>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_98(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckTypedArrayValid>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_99(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckUint32IsSmi>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_100(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckValue>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_101(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckValueEqualsInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_102(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckValueEqualsString>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_103(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedFloat64ToInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_104(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedFloat64ToSmiSizedInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_105(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedFloat64ToUint32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_106(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedHoleyFloat64ToFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_107(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedHoleyFloat64ToInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_108(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedHoleyFloat64ToSmiSizedInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_109(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedHoleyFloat64ToUint32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_110(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedInt32ToUint32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_111(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedIntPtrToInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_112(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedIntPtrToUint32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_113(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedInternalizedString>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_114(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedNumberOrOddballToFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_115(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedNumberOrOddballToHoleyFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_116(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedNumberOrOddballToUint8Clamped>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_117(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedNumberToFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_118(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedNumberToInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_119(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedObjectToIndex>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_120(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedSmiDecrement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_121(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedSmiIncrement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_122(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedSmiSizedInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_123(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedSmiTagFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_124(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedSmiTagHoleyFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_125(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedSmiTagInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_126(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedSmiTagIntPtr>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_127(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedSmiTagUint32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_128(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedSmiUntag>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_129(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckedUint32ToInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_130(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCheckpointedJump>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_131(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyConsStringMap>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_132(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyConstantGapMove>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_133(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyConstruct>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_134(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyConstructForwardVarargs>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_135(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyConstructWithSpread>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_136(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyConvertHoleToUndefined>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_137(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyConvertReceiver>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_138(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCreateArrayLiteral>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_139(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCreateClosure>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_140(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCreateFastArrayElements>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_141(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCreateFunctionContext>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_142(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCreateObjectLiteral>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_143(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCreateRegExpLiteral>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_144(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCreateShallowArrayLiteral>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_145(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCreateShallowObjectLiteral>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_146(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyDead>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_147(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyDeadValue>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_148(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyDebugBreak>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_149(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyDefineKeyedOwnGeneric>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_150(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyDefineNamedOwnGeneric>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_151(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyDeleteProperty>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_152(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyDeopt>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_153(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyEnsureWritableFastElements>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_154(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyExtendPropertiesBackingStore>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_155(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFastCreateClosure>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_156(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64Abs>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_157(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64Add>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_158(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64Compare>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_159(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64Constant>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_160(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64CountLeadingZeros>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_161(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64Divide>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_162(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64Exponentiate>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_163(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64Ieee754Binary>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_164(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64Ieee754Unary>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_165(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64Max>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_166(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64Min>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_167(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64Modulus>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_168(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64Multiply>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_169(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64Negate>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_170(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64Round>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_171(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64RoundToFloat32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_172(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64SameValue>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_173(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64SpeculateSafeAdd>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_174(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64Sqrt>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_175(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64Subtract>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_176(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64ToBoolean>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_177(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64ToSilencedFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_178(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64ToString>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_179(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64ToTagged>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_180(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFloat64ToUint8Clamped>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_181(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyForInNext>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_182(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyForInPrepare>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_183(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFulfillPromise>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_184(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyFunctionEntryStackCheck>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_185(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGapMove>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_186(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGeneratorRestoreRegister>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_187(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGeneratorStore>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_188(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericAdd>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_189(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericBitwiseAnd>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_190(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericBitwiseNot>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_191(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericBitwiseOr>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_192(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericBitwiseXor>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_193(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericDecrement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_194(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericDivide>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_195(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericEqual>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_196(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericExponentiate>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_197(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericGreaterThan>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_198(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericGreaterThanOrEqual>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_199(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericIncrement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_200(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericLessThan>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_201(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericLessThanOrEqual>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_202(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericModulus>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_203(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericMultiply>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_204(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericNegate>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_205(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericShiftLeft>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_206(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericShiftRight>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_207(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericShiftRightLogical>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_208(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericStrictEqual>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_209(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGenericSubtract>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_210(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGetContinuationPreservedEmbedderData>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_211(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGetIterator>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_212(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGetKeyedGeneric>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_213(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGetSecondReturnedValue>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_214(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyGetTemplateObject>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_215(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyHandleNoHeapWritesInterrupt>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_216(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyHasInPrototypeChain>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_217(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyHeapConstant>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_218(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyHoleyFloat64Constant>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_219(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyHoleyFloat64IsUndefinedOrHole>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_220(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyHoleyFloat64ToTagged>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_221(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyIdentity>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_222(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInitialValue>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_223(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32AbsWithOverflow>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_224(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32Add>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_225(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32AddWithOverflow>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_226(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32BitwiseAnd>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_227(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32BitwiseNot>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_228(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32BitwiseOr>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_229(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32BitwiseXor>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_230(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32Compare>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_231(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32Constant>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_232(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32CountLeadingZeros>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_233(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32Decrement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_234(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32DecrementWithOverflow>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_235(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32Divide>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_236(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32DivideWithOverflow>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_237(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32Increment>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_238(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32IncrementWithOverflow>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_239(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32ModulusWithOverflow>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_240(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32Multiply>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_241(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32MultiplyOverflownBits>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_242(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32MultiplyWithOverflow>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_243(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32NegateWithOverflow>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_244(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32ShiftLeft>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_245(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32ShiftRight>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_246(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32ShiftRightLogical>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_247(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32Subtract>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_248(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32SubtractWithOverflow>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_249(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32ToBoolean>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_250(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32ToNumber>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_251(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32ToString>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_252(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyInt32ToUint8Clamped>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_253(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyIntPtrConstant>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_254(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyIntPtrToBoolean>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_255(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyIntPtrToNumber>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_256(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyJump>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_257(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyJumpLoop>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_258(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadContextSlot>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_259(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadContextSlotNoCells>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_260(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadDataViewByteLength>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_261(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadDataViewDataPointer>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_262(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadDictionaryField>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_263(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadDoubleConstantTypedArrayElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_264(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadDoubleDataViewElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_265(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadDoubleTypedArrayElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_266(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadEnumCacheLength>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_267(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadFixedArrayElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_268(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadFixedDoubleArrayElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_269(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_270(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadGlobal>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_271(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadHoleyFixedDoubleArrayElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_272(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_273(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadInt32DataViewElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_274(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadNamedFromSuperGeneric>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_275(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadNamedGeneric>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_276(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadSignedIntConstantTypedArrayElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_277(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadSignedIntTypedArrayElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_278(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadTaggedField_2>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_279(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadTaggedFieldByFieldIndex>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_280(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadTypedArrayLength>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_281(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadUint32DataViewElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_282(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadUnsignedIntConstantTypedArrayElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_283(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLoadUnsignedIntTypedArrayElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_284(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyLogicalNot>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_285(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyMajorGCForCompilerTesting>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_286(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyMapPrototypeGet>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_287(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyMapPrototypeGetInt32Key>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_288(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyMaybeGrowFastElements>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_289(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyMigrateMapIfNeeded>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_290(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyNewConsString>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_291(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyNumberToString>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_292(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyObjectIsArray>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_293(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyProcessWasmArgument>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_294(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyReduceInterruptBudgetForLoop>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_295(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyReduceInterruptBudgetForReturn>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_296(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyRegisterInput>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_297(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyRestLength>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_298(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyRetain>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_299(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyReturn>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_300(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyReturnedValue>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_301(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyRootConstant>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_302(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeySetContinuationPreservedEmbedderData>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_303(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeySetKeyedGeneric>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_304(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeySetNamedGeneric>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_305(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeySetPendingMessage>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_306(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeySetPrototypeHas>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_307(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeySmiConstant>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_308(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeySmiToString>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_309(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreContextSlotWithWriteBarrier>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_310(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreDoubleConstantTypedArrayElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_311(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreDoubleDataViewElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_312(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreDoubleTypedArrayElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_313(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreFixedArrayElementNoWriteBarrier>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_314(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreFixedArrayElementWithWriteBarrier>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_315(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreFixedDoubleArrayElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_316(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreFixedDoubleArrayHole>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_317(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreFixedHoleyDoubleArrayElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_318(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_319(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreFloat64ContextCell>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_320(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreGlobal>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_321(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreInArrayLiteralGeneric>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_322(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_323(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreInt32ContextCell>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_324(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreInt32DataViewElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_325(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreIntConstantTypedArrayElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_326(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreIntTypedArrayElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_327(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreMap>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_328(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreSmiContextCell>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_329(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreTaggedFieldNoWriteBarrier>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_330(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreTaggedFieldWithWriteBarrier>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_331(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStoreTrustedPointerFieldWithWriteBarrier>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_332(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStringAt>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_333(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStringConcat>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_334(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStringEqual>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_335(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStringIndexOf>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_336(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStringLength>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_337(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStringLocaleCompareIntl>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_338(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStringSlice>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_339(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStringSubstring>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_340(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeySwitch>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_341(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTaggedCountLeadingZeros>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_342(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTaggedEqual>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_343(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTaggedIndexConstant>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_344(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTaggedNotEqual>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_345(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTestInstanceOf>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_346(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTestTypeOf>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_347(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTestUndetectable>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_348(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyThrow>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_349(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyThrowIfNotCallable>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_350(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyThrowIfNotSuperConstructor>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_351(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyThrowReferenceErrorIfTdzHole>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_352(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyThrowSuperAlreadyCalledIfNotTdzHole>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_353(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyThrowSuperNotCalledIfTdzHole>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_354(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyToBoolean>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_355(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyToBooleanLogicalNot>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_356(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyToName>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_357(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyToNumberOrNumeric>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_358(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyToObject>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_359(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyToString>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_360(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTransitionAndStoreArrayElement>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_361(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTransitionElementsKind>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_362(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTransitionElementsKindOrCheckMap>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_363(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTrap>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_364(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTruncateCheckedNumberAsSafeIntToInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_365(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTruncateCheckedNumberOrOddballToInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_366(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTruncateFloat64AsSafeIntToInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_367(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTruncateFloat64ToInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_368(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTruncateHoleyFloat64AsSafeIntToInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_369(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTruncateHoleyFloat64ToInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_370(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTruncateUint32ToInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_371(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTruncateUnsafeNumberAsSafeIntToInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_372(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTruncateUnsafeNumberOrOddballToInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_373(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTrustedConstant>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_374(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyTurbofanStaticAssert>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_375(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyUint32Constant>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_376(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyUint32ToNumber>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_377(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyUint32ToUint8Clamped>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_378(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyUnsafeFloat64ToHoleyFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_379(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyUnsafeFloat64ToInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_380(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyUnsafeHoleyFloat64ToFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_381(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyUnsafeHoleyFloat64ToInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_382(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyUnsafeInt32ToUint32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_383(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyUnsafeNumberOrOddballToFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_384(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyUnsafeNumberOrOddballToHoleyFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_385(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyUnsafeNumberToFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_386(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyUnsafeSmiTagFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_387(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyUnsafeSmiTagHoleyFloat64>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_388(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyUnsafeSmiTagInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_389(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyUnsafeSmiTagIntPtr>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_390(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyUnsafeSmiTagUint32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_391(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyUnsafeSmiUntag>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_392(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyUnwrapStringWrapper>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_393(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyUpdateJSArrayLength>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_394(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyVirtualObject>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_395(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyWeakMapPrototypeGet>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_396(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyPhi>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_397(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyPhi_2>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_398(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyValueNode>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_399(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyVirtualObject_2>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_string_hash(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKey<StringHash, string_view, true, 0>>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_i32(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyI32I32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_op_index_pair(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyOpIndexPair>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_phi(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyPhiPair>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_value_node(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyValueNodePair>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_u32(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyU32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_usize(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyUsize>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_wasm_code_pointer(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyWasmCodePointer>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_block_index(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBlockIndex>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_memory_address(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyMemoryAddress>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_op_index_hash(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyOpIndex>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_string(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStringV>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_none(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyNone>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_object_field(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyObjectField>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_base_page(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBasePage>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_mutable_page(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKey<HashMutablePage, Ptr<MutablePage>, false, 8>>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_object_hasher(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCppGCManagedBase>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_object_hasher_2(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyCppHeapExternalObject>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_object_hasher_3(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyExternalString>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_object_hasher_4(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKey<ObjectHasher, TaggedHeapObject, false, 8>>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_object_hasher_5(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyJSObject>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_object_hasher_6(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyStringTagged>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_build_wasm_stack_entry_wrapper_closure(p0: usize, p1: usize, p2: i32) {
    invoke_object_with_2_args::<_, _, WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure>(
        rt::same_bytes(p0),
        p1,
        p2,
    )
}

pub unsafe fn invoke_object_plain_build_wasm_stack_entry_wrapper_closure_2(p0: usize, p1: usize, p2: i32) {
    invoke_object_with_2_args::<_, _, WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2>(
        rt::same_bytes(p0),
        p1,
        p2,
    )
}

pub unsafe fn invoke_object_plain_out_of_line_allocate_impl_closure(p0: usize) -> bool {
    invoke_object_bool::<OutOfLineAllocateImplClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_new_js_dispatch_handle_closure(p0: usize) -> bool {
    function_ref::invoke_object::<_, NewJSDispatchHandleClosure<LocalFactory>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_new_js_dispatch_handle_closure_2(p0: usize) -> bool {
    function_ref::invoke_object::<_, NewJSDispatchHandleClosure<Factory>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_allocate_external_backing_store_closure(p0: usize) -> bool {
    invoke_object_bool::<AllocateExternalBackingStoreClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_virtual_arguments_object_closure_branch_result(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_with_arg::<
        BranchResult,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::UnmappedArguments as u8 }>,
    >(rt::same_bytes(p0), Ptr::new(p1)) as i32
}

pub unsafe fn invoke_object_plain_build_virtual_arguments_object_closure_branch_result_2(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_with_arg::<
        BranchResult,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::MappedArguments as u8 }>,
    >(rt::same_bytes(p0), Ptr::new(p1)) as i32
}

pub unsafe fn invoke_object_plain_build_virtual_arguments_object_closure_branch_result_3(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_with_arg::<
        BranchResult,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::RestParameter as u8 }>,
    >(rt::same_bytes(p0), Ptr::new(p1)) as i32
}

pub unsafe fn invoke_object_plain_build_virtual_arguments_object_closure_reduce_result_2(p0: usize) -> ReduceResult {
    invoke_object_reduce_result_build_virtual_arguments_object_closure::<{ CreateArgumentsType::MappedArguments as u8 }>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_build_virtual_arguments_object_closure_reduce_result(p0: usize) -> ReduceResult {
    invoke_object_reduce_result_build_virtual_arguments_object_closure::<{ CreateArgumentsType::RestParameter as u8 }>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_build_virtual_arguments_object_closure_reduce_result_3(p0: usize) -> ReduceResult {
    invoke_object_reduce_result_build_virtual_arguments_object_closure::<{ CreateArgumentsType::UnmappedArguments as u8 }>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_build_virtual_arguments_object_closure_reduce_result_5(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<
        MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::RestParameter as u8 }>,
        ValueNode,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_virtual_arguments_object_closure_reduce_result_4(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<
        MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::MappedArguments as u8 }>,
        ValueNode,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_virtual_arguments_object_closure_reduce_result_6(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<
        MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::UnmappedArguments as u8 }>,
        ValueNode,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_new_cons_string_closure(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<MaglevGraphBuilderTryBuildNewConsStringClosure, _>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_new_cons_string_closure_2(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<MaglevGraphBuilderTryBuildNewConsStringClosure_2, _>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_branch_result_6(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_with_arg::<
        BranchResult,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::GreaterThanOrEqual as u8 }>,
    >(rt::same_bytes(p0), Ptr::new(p1)) as i32
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_branch_result(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_with_arg::<
        BranchResult,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::LessThan as u8 }>,
    >(rt::same_bytes(p0), Ptr::new(p1)) as i32
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_branch_result_3(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_with_arg::<
        BranchResult,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::LessThanOrEqual as u8 }>,
    >(rt::same_bytes(p0), Ptr::new(p1)) as i32
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_branch_result_2(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_with_arg::<
        BranchResult,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::StrictEqual as u8 }>,
    >(rt::same_bytes(p0), Ptr::new(p1)) as i32
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_branch_result_4(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_with_arg::<
        BranchResult,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::GreaterThan as u8 }>,
    >(rt::same_bytes(p0), Ptr::new(p1)) as i32
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_branch_result_5(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_with_arg::<
        BranchResult,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        MaglevGraphBuilderVisitCompareOperationClosure<{ Operation::Equal as u8 }>,
    >(rt::same_bytes(p0), Ptr::new(p1)) as i32
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_2(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<
        MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::GreaterThanOrEqual as u8 }>,
        RootConstant,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_4(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<
        MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::LessThanOrEqual as u8 }>,
        RootConstant,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_5(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<
        MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::Equal as u8 }>,
        RootConstant,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<
        MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::StrictEqual as u8 }>,
        RootConstant,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_3(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<
        MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::GreaterThan as u8 }>,
        RootConstant,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_6(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<
        MaglevGraphBuilderVisitCompareOperationClosure_3<{ Operation::LessThan as u8 }>,
        RootConstant,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_10(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::LessThan as u8 }>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_9(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::LessThanOrEqual as u8 }>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_11(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::StrictEqual as u8 }>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_7(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::Equal as u8 }>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_12(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::GreaterThanOrEqual as u8 }>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_8(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevGraphBuilderVisitCompareOperationClosure_4<{ Operation::GreaterThan as u8 }>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_branch_result_12(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_with_arg::<
        BranchResult,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::LessThanOrEqual as u8 }>,
    >(rt::same_bytes(p0), Ptr::new(p1)) as i32
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_branch_result_11(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_with_arg::<
        BranchResult,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::Equal as u8 }>,
    >(rt::same_bytes(p0), Ptr::new(p1)) as i32
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_branch_result_9(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_with_arg::<
        BranchResult,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::GreaterThan as u8 }>,
    >(rt::same_bytes(p0), Ptr::new(p1)) as i32
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_branch_result_7(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_with_arg::<
        BranchResult,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::GreaterThanOrEqual as u8 }>,
    >(rt::same_bytes(p0), Ptr::new(p1)) as i32
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_branch_result_8(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_with_arg::<
        BranchResult,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::StrictEqual as u8 }>,
    >(rt::same_bytes(p0), Ptr::new(p1)) as i32
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_branch_result_10(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_with_arg::<
        BranchResult,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        MaglevGraphBuilderVisitCompareOperationClosure_2<{ Operation::LessThan as u8 }>,
    >(rt::same_bytes(p0), Ptr::new(p1)) as i32
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_14(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::LessThanOrEqual as u8 }>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_13(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::GreaterThan as u8 }>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_15(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::LessThan as u8 }>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_17(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::StrictEqual as u8 }>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_18(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::Equal as u8 }>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_16(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevGraphBuilderVisitCompareOperationClosure_5<{ Operation::GreaterThanOrEqual as u8 }>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_21(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<
        MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::LessThan as u8 }>,
        RootConstant,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_20(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<
        MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::Equal as u8 }>,
        RootConstant,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_23(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<
        MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::GreaterThan as u8 }>,
        RootConstant,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_24(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<
        MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::LessThanOrEqual as u8 }>,
        RootConstant,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_19(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<
        MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::GreaterThanOrEqual as u8 }>,
        RootConstant,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_visit_compare_operation_closure_reduce_result_22(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<
        MaglevGraphBuilderVisitCompareOperationClosure_6<{ Operation::StrictEqual as u8 }>,
        RootConstant,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_type_of_closure_branch_result(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_with_arg::<
        BranchResult,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure,
    >(rt::same_bytes(p0), Ptr::new(p1)) as i32
}

pub unsafe fn invoke_object_plain_try_reduce_type_of_closure_reduce_result(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2, _>(rt::same_bytes(
        p0,
    ))
}

pub unsafe fn invoke_object_plain_try_reduce_type_of_closure_reduce_result_2(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3, _>(rt::same_bytes(
        p0,
    ))
}

pub unsafe fn invoke_object_plain_try_build_named_access_closure_4(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, TryBuildNamedAccessClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_named_access_closure_3(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, TryBuildNamedAccessClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_named_access_closure_6(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, TryBuildNamedAccessClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_named_access_closure(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, TryBuildNamedAccessClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_named_access_closure_7(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, TryBuildNamedAccessClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_named_access_closure_2(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, TryBuildNamedAccessClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_named_access_closure_5(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, TryBuildNamedAccessClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_element_access_on_string_closure(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<TryBuildElementAccessOnStringClosure, _>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_element_access_on_typed_array_closure(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<TryBuildElementAccessOnTypedArrayClosure, _>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_element_load_on_js_array_or_js_object_closure(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<BuildElementLoadOnJSArrayOrJSObjectClosure, _>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_proxy_property_access_closure_branch_result_3(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_with_arg::<
        BranchResult,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        MaglevGraphBuilderTryBuildProxyPropertyAccessClosure,
    >(rt::same_bytes(p0), Ptr::new(p1)) as i32
}

pub unsafe fn invoke_object_plain_try_build_proxy_property_access_closure_branch_result_2(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_with_arg::<
        BranchResult,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        MaglevGraphBuilderTryBuildProxyPropertyAccessClosure,
    >(rt::same_bytes(p0), Ptr::new(p1)) as i32
}

pub unsafe fn invoke_object_plain_try_build_proxy_property_access_closure_branch_result(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_with_arg::<
        BranchResult,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        MaglevGraphBuilderTryBuildProxyPropertyAccessClosure,
    >(rt::same_bytes(p0), Ptr::new(p1)) as i32
}

pub unsafe fn invoke_object_plain_try_build_proxy_property_access_closure_reduce_result_2(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_proxy_property_access_closure_reduce_result(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_proxy_property_access_closure_reduce_result_3(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_proxy_property_access_closure_reduce_result_4(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_proxy_property_access_closure_reduce_result_6(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_proxy_property_access_closure_reduce_result_5(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_array_for_each_closure_lazy_deopt_frame_scope(
    p0: *mut MaglevReducerLazyDeoptFrameScope<MaglevGraphBuilder>,
    p1: usize,
    p2: usize,
    p3: *mut ValueNode,
    p4: *mut ValueNode,
    p5: *mut ValueNode,
    p6: *mut ValueNode,
    p7: *mut ValueNode,
    p8: *mut ValueNode,
) {
    invoke_object_js_function_ref::<
        MaglevReducerLazyDeoptFrameScope<MaglevGraphBuilder>,
        MaglevGraphBuilderTryReduceArrayForEachClosure,
    >(
        Ptr::new(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        Ptr::new(p3),
        Ptr::new(p4),
        Ptr::new(p5),
        Ptr::new(p6),
        Ptr::new(p7),
        Ptr::new(p8),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_array_for_each_closure_eager_deopt_frame_scope(
    p0: *mut MaglevReducerEagerDeoptFrameScope<MaglevGraphBuilder>,
    p1: usize,
    p2: usize,
    p3: *mut ValueNode,
    p4: *mut ValueNode,
    p5: *mut ValueNode,
    p6: *mut ValueNode,
    p7: *mut ValueNode,
    p8: *mut ValueNode,
) {
    invoke_object_js_function_ref::<
        MaglevReducerEagerDeoptFrameScope<MaglevGraphBuilder>,
        MaglevGraphBuilderTryReduceArrayForEachClosure_2,
    >(
        Ptr::new(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        Ptr::new(p3),
        Ptr::new(p4),
        Ptr::new(p5),
        Ptr::new(p6),
        Ptr::new(p7),
        Ptr::new(p8),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_array_map_closure_reduce_result_void_ptr(
    p0: usize,
    p1: *mut ValueNode,
) -> ReduceResult {
    invoke_object_with_arg::<_, Ptr<ValueNode>, MaglevGraphBuilderTryReduceArrayMapClosure_3>(
        rt::same_bytes(p0),
        Ptr::new(p1),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_array_map_closure_reduce_result_value_node(
    p0: usize,
    p1: *mut ValueNode,
    p2: *mut ValueNode,
) -> ReduceResult {
    invoke_object(rt::same_bytes(p0), Ptr::new(p1), Ptr::new(p2))
}

///
/// invoke_object and invoke_function provide static "Invoke" functions that can be
/// used as Invokers for objects or functions respectively.
///
/// static_cast<R> handles the case the return type is void.
pub unsafe fn invoke_object(ptr: VoidPtr, args: Ptr<ValueNode>, args_2: Ptr<ValueNode>) -> ReduceResult {
    invoke_4::<_, Ptr<MaglevGraphBuilderTryReduceArrayMapClosure_4>, _, _, _>(ptr.obj.cast(), args, args_2)
}

pub unsafe fn invoke_object_plain_try_reduce_array_map_closure_lazy_deopt_frame_scope(
    p0: *mut MaglevReducerLazyDeoptFrameScope<MaglevGraphBuilder>,
    p1: usize,
    p2: usize,
    p3: *mut ValueNode,
    p4: *mut ValueNode,
    p5: *mut ValueNode,
    p6: *mut ValueNode,
    p7: *mut ValueNode,
    p8: *mut ValueNode,
) {
    invoke_object_js_function_ref::<
        MaglevReducerLazyDeoptFrameScope<MaglevGraphBuilder>,
        MaglevGraphBuilderTryReduceArrayMapClosure,
    >(
        Ptr::new(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        Ptr::new(p3),
        Ptr::new(p4),
        Ptr::new(p5),
        Ptr::new(p6),
        Ptr::new(p7),
        Ptr::new(p8),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_array_map_closure_eager_deopt_frame_scope(
    p0: *mut MaglevReducerEagerDeoptFrameScope<MaglevGraphBuilder>,
    p1: usize,
    p2: usize,
    p3: *mut ValueNode,
    p4: *mut ValueNode,
    p5: *mut ValueNode,
    p6: *mut ValueNode,
    p7: *mut ValueNode,
    p8: *mut ValueNode,
) {
    invoke_object_js_function_ref::<
        MaglevReducerEagerDeoptFrameScope<MaglevGraphBuilder>,
        MaglevGraphBuilderTryReduceArrayMapClosure_2,
    >(
        Ptr::new(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        Ptr::new(p3),
        Ptr::new(p4),
        Ptr::new(p5),
        Ptr::new(p6),
        Ptr::new(p7),
        Ptr::new(p8),
    )
}

pub unsafe fn invoke_object_plain_try_with_array_iteration_args_closure(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, TryWithArrayIterationArgsClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_with_array_iteration_args_closure_4(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, TryWithArrayIterationArgsClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_with_array_iteration_args_closure_3(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, TryWithArrayIterationArgsClosure<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_with_array_iteration_args_closure_5(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, TryWithArrayIterationArgsClosure_2<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_with_array_iteration_args_closure_7(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, TryWithArrayIterationArgsClosure_2<MaglevGraphOptimizer>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_with_array_iteration_args_closure_6(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, TryWithArrayIterationArgsClosure<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_with_array_iteration_args_closure_8(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, TryWithArrayIterationArgsClosure_2<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_with_array_iteration_args_closure_2(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, TryWithArrayIterationArgsClosure_2<MaglevGraphOptimizer>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_4(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphBuilder>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_2(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphBuilder>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_3(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphOptimizer>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_5(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphBuilder>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_6(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_7(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphBuilder>>(rt::same_bytes(
        p0,
    ))
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_8(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_10(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_9(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphBuilder>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_11(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_12(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphBuilder>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_build_int32_max_closure(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerBuildInt32MaxClosure<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_max_closure_2(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerBuildInt32MaxClosure<MaglevGraphOptimizer>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_max_closure_3(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerBuildInt32MaxClosure_2<MaglevGraphOptimizer>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_max_closure_4(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerBuildInt32MaxClosure_2<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_min_closure(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerBuildInt32MinClosure<MaglevGraphOptimizer>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_min_closure_2(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerBuildInt32MinClosure<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_min_closure_4(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerBuildInt32MinClosure_2<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_min_closure_3(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerBuildInt32MinClosure_2<MaglevGraphOptimizer>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_sign_closure(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevReducerBuildInt32SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_sign_closure_2(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerBuildInt32SignClosure_3<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_sign_closure_3(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerBuildInt32SignClosure_4<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_sign_closure_4(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevReducerBuildInt32SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_sign_closure_5(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevReducerBuildInt32SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_sign_closure_6(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerBuildInt32SignClosure<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_sign_closure_7(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerBuildInt32SignClosure_2<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_sign_closure_8(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevReducerBuildInt32SignClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_float64_sign_closure(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevReducerBuildFloat64SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_float64_sign_closure_2(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerBuildFloat64SignClosure_3<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_float64_sign_closure_3(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerBuildFloat64SignClosure_4<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_float64_sign_closure_4(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevReducerBuildFloat64SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_float64_sign_closure_5(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevReducerBuildFloat64SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_float64_sign_closure_6(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerBuildFloat64SignClosure<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_float64_sign_closure_8(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerBuildFloat64SignClosure_2<MaglevGraphOptimizer>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_float64_sign_closure_7(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerBuildFloat64SignClosure_2<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_char_at_closure(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphBuilder>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_char_at_closure_2(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_char_at_closure_3(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphBuilder>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_char_at_closure_4(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_char_code_at_closure_2(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<MaglevGraphBuilder>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_char_code_at_closure(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_char_code_at_closure_4(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_char_code_at_closure_3(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<MaglevGraphBuilder>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_code_point_at_closure_2(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerTryReduceStringPrototypeCodePointAtClosure<MaglevGraphBuilder>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_code_point_at_closure(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevReducerTryReduceStringPrototypeCodePointAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_code_point_at_closure_4(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<MaglevGraphBuilder>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_code_point_at_closure_3(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_slice_closure_2(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<
        MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
        _,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_slice_closure(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphBuilder>, _>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_slice_closure_3(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<
        _,
        MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_slice_closure_4(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphBuilder>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_allocate_and_partially_commit_memory_closure(p0: usize) -> bool {
    function_ref::invoke_object::<_, BackingStoreTryAllocateAndPartiallyCommitMemoryClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_allocate_and_partially_commit_memory_closure_2(p0: usize) -> bool {
    function_ref::invoke_object::<_, BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_get_buffer_size_and_alignment_for_closure_2(p0: usize, p1: usize, p2: i32) {
    invoke_object_with_2_args::<_, _, GetBufferSizeAndAlignmentForClosure<CanonicalValueType>>(
        rt::same_bytes(p0),
        p1,
        p2,
    )
}

pub unsafe fn invoke_object_plain_get_buffer_size_and_alignment_for_closure(p0: usize, p1: usize, p2: i32) {
    invoke_object_with_2_args::<_, _, GetBufferSizeAndAlignmentForClosure<ValueType>>(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn invoke_object_plain_maglev_graph_builder_closure(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevGraphBuilderClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_maglev_graph_builder_closure_2(p0: usize) -> ReduceResult {
    function_ref::invoke_object::<_, MaglevGraphBuilderClosure_2>(rt::same_bytes(p0))
}
