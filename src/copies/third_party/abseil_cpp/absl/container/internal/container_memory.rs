// Copyright 2018 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/container/internal/container_memory.h

use crate::lib::functional::equal_to;
use crate::lib::memory::{AllocatorU32PairRegallocLoopInfo, UniquePtrTypedSlots, allocator, allocator_traits};
use crate::lib::new::launder;
use crate::lib::optional::{OptionalMoveBaseVariablePairZoneVector, optional_2};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{tuple, tuple_5};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{
    PairBlockIndex, PairHeapObjectTaggedConstHeapObject, PairStringBasicStringConstHeapEntry, PairU32ConstU8, pair,
    piecewise_construct_t,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::hashing::hash;
use crate::src::base::small_vector::SmallVector;
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MemoryAddress;
use crate::src::compiler::turboshaft::operations::AllocateOp;
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableKeyKeyDataOpIndex, SnapshotTableKeyObjectField, SnapshotTableSnapshot,
};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::ElidedStringPart;
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::InsertSlot;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base_page;
use crate::src::heap::base_page::HashBasePage;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::mutable_page::{HashMutablePage, MutablePage};
use crate::src::heap::normal_page::NormalPage;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertEscapeAnalysisElided,
    AssertInt32, AssertPeeled, AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType, BigIntBinaryOperation,
    BigIntCompare, BigIntNegate, BranchIfFloat64Compare, BranchIfFloat64IsHole, BranchIfFloat64IsUndefinedOrHole,
    BranchIfFloat64ToBooleanTrue, BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32BitwiseAndNonZero,
    BranchIfInt32Compare, BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue, BranchIfJSReceiver,
    BranchIfReferenceEqual, BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue, BranchIfTypedArrayBounds,
    BranchIfUint32Compare, BranchIfUndefinedOrNull, BranchIfUndetectable, BuiltinStringFromCharCode,
    BuiltinStringPrototypeCharCodeOrCodePointAt, Call, CallBuiltin, CallForwardVarargs, CallKnownApiFunction,
    CallKnownBuiltin, CallKnownJSFunction, CallRuntime, CallSelf, CallWithArrayLike, CallWithSpread,
    ChangeFloat64ToHoleyFloat64, ChangeInt32ToFloat64, ChangeInt32ToHoleyFloat64, ChangeIntPtrToFloat64,
    ChangeUint32ToFloat64, ChangeUint32ToHoleyFloat64, CheckCacheIndicesNotCleared, CheckConstructResult,
    CheckDerivedConstructResult, CheckDetectableCallable, CheckDynamicValue, CheckFloat64IsSmi, CheckFloat64SameValue,
    CheckHeapObject, CheckHoleyFloat64IsSmi, CheckHoleyFloat64NotHoleOrUndefined, CheckHomomorphicMap,
    CheckInstanceType, CheckInt32Condition, CheckInt32IsSmi, CheckIntPtrIsSmi, CheckJSDataViewBounds,
    CheckJSReceiverOrNullOrUndefined, CheckMaglevType, CheckMaps, CheckMapsWithAlreadyLoadedMap,
    CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, CheckNotHole, CheckNotUndefined, CheckNumber, CheckSmi,
    CheckString, CheckStringOrOddball, CheckStringOrStringWrapper, CheckSymbol, CheckTypedArrayBounds,
    CheckTypedArrayValid, CheckUint32IsSmi, CheckValue, CheckValueEqualsInt32, CheckValueEqualsString,
    CheckedFloat64ToInt32, CheckedFloat64ToSmiSizedInt32, CheckedFloat64ToUint32, CheckedHoleyFloat64ToFloat64,
    CheckedHoleyFloat64ToInt32, CheckedHoleyFloat64ToSmiSizedInt32, CheckedHoleyFloat64ToUint32, CheckedInt32ToUint32,
    CheckedIntPtrToInt32, CheckedIntPtrToUint32, CheckedInternalizedString, CheckedNumberOrOddballToFloat64,
    CheckedNumberOrOddballToHoleyFloat64, CheckedNumberOrOddballToUint8Clamped, CheckedNumberToFloat64,
    CheckedNumberToInt32, CheckedObjectToIndex, CheckedSmiDecrement, CheckedSmiIncrement, CheckedSmiSizedInt32,
    CheckedSmiTagFloat64, CheckedSmiTagHoleyFloat64, CheckedSmiTagInt32, CheckedSmiTagIntPtr, CheckedSmiTagUint32,
    CheckedSmiUntag, CheckedUint32ToInt32, CheckpointedJump, ConsStringMap, ConstantGapMove, Construct,
    ConstructForwardVarargs, ConstructWithSpread, ConvertHoleToUndefined, ConvertReceiver, CreateArrayLiteral,
    CreateClosure, CreateFastArrayElements, CreateFunctionContext, CreateObjectLiteral, CreateRegExpLiteral,
    CreateShallowArrayLiteral, CreateShallowObjectLiteral, Dead, DeadValue, DebugBreak, DefineKeyedOwnGeneric,
    DefineNamedOwnGeneric, DeleteProperty, Deopt, DeoptFrame, EnsureWritableFastElements, ExtendPropertiesBackingStore,
    FastCreateClosure, Float64Abs, Float64Add, Float64Compare, Float64Constant, Float64CountLeadingZeros,
    Float64Divide, Float64Exponentiate, Float64Ieee754Binary, Float64Ieee754Unary, Float64Max, Float64Min,
    Float64Modulus, Float64Multiply, Float64Negate, Float64Round, Float64RoundToFloat32, Float64SameValue,
    Float64SpeculateSafeAdd, Float64Sqrt, Float64Subtract, Float64ToBoolean, Float64ToSilencedFloat64, Float64ToString,
    Float64ToTagged, Float64ToUint8Clamped, ForInNext, ForInPrepare, FulfillPromise, FunctionEntryStackCheck, GapMove,
    GeneratorRestoreRegister, GeneratorStore, GenericAdd, GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr,
    GenericBitwiseXor, GenericDecrement, GenericDivide, GenericEqual, GenericExponentiate, GenericGreaterThan,
    GenericGreaterThanOrEqual, GenericIncrement, GenericLessThan, GenericLessThanOrEqual, GenericModulus,
    GenericMultiply, GenericNegate, GenericShiftLeft, GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual,
    GenericSubtract, GetContinuationPreservedEmbedderData, GetIterator, GetKeyedGeneric, GetSecondReturnedValue,
    GetTemplateObject, HandleNoHeapWritesInterrupt, HasInPrototypeChain, HeapConstant, HoleyFloat64Constant,
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Identity, InitialValue, InlinedAllocation,
    Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr,
    Int32BitwiseXor, Int32Compare, Int32Constant, Int32CountLeadingZeros, Int32Decrement, Int32DecrementWithOverflow,
    Int32Divide, Int32DivideWithOverflow, Int32Increment, Int32IncrementWithOverflow, Int32ModulusWithOverflow,
    Int32Multiply, Int32MultiplyOverflownBits, Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft,
    Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract, Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber,
    Int32ToString, Int32ToUint8Clamped, IntPtrConstant, IntPtrToBoolean, IntPtrToNumber, Jump, JumpLoop,
    LoadContextSlot, LoadContextSlotNoCells, LoadDataViewByteLength, LoadDataViewDataPointer, LoadDictionaryField,
    LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement, LoadDoubleTypedArrayElement, LoadEnumCacheLength,
    LoadFixedArrayElement, LoadFixedDoubleArrayElement, LoadFloat64, LoadGlobal, LoadHoleyFixedDoubleArrayElement,
    LoadInt32, LoadInt32DataViewElement, LoadNamedFromSuperGeneric, LoadNamedGeneric,
    LoadSignedIntConstantTypedArrayElement, LoadSignedIntTypedArrayElement, LoadTaggedField,
    LoadTaggedFieldByFieldIndex, LoadTypedArrayLength, LoadUint32DataViewElement,
    LoadUnsignedIntConstantTypedArrayElement, LoadUnsignedIntTypedArrayElement, LogicalNot, MajorGCForCompilerTesting,
    MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, NodeBase,
    NumberToString, ObjectIsArray, Phi, ProcessWasmArgument, ReduceInterruptBudgetForLoop,
    ReduceInterruptBudgetForReturn, RegisterInput, RestLength, Retain, Return, ReturnedValue, RootConstant,
    SetContinuationPreservedEmbedderData, SetKeyedGeneric, SetNamedGeneric, SetPendingMessage, SetPrototypeHas,
    SmiConstant, SmiToString, StoreContextSlotWithWriteBarrier, StoreDoubleConstantTypedArrayElement,
    StoreDoubleDataViewElement, StoreDoubleTypedArrayElement, StoreFixedArrayElementNoWriteBarrier,
    StoreFixedArrayElementWithWriteBarrier, StoreFixedDoubleArrayElement, StoreFixedDoubleArrayHole,
    StoreFixedHoleyDoubleArrayElement, StoreFloat64, StoreFloat64ContextCell, StoreGlobal, StoreInArrayLiteralGeneric,
    StoreInt32, StoreInt32ContextCell, StoreInt32DataViewElement, StoreIntConstantTypedArrayElement,
    StoreIntTypedArrayElement, StoreMap, StoreSmiContextCell, StoreTaggedFieldNoWriteBarrier,
    StoreTaggedFieldWithWriteBarrier, StoreTrustedPointerFieldWithWriteBarrier, StringAt, StringConcat, StringEqual,
    StringIndexOf, StringLength, StringLocaleCompareIntl, StringSlice, StringSubstring, Switch,
    TaggedCountLeadingZeros, TaggedEqual, TaggedIndexConstant, TaggedNotEqual, TestInstanceOf, TestTypeOf,
    TestUndetectable, Throw, ThrowIfNotCallable, ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole,
    ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole, ToBoolean, ToBooleanLogicalNot, ToName,
    ToNumberOrNumeric, ToObject, ToString, TransitionAndStoreArrayElement, TransitionElementsKind,
    TransitionElementsKindOrCheckMap, Trap, TruncateCheckedNumberAsSafeIntToInt32,
    TruncateCheckedNumberOrOddballToInt32, TruncateFloat64AsSafeIntToInt32, TruncateFloat64ToInt32,
    TruncateHoleyFloat64AsSafeIntToInt32, TruncateHoleyFloat64ToInt32, TruncateUint32ToInt32,
    TruncateUnsafeNumberAsSafeIntToInt32, TruncateUnsafeNumberOrOddballToInt32, TrustedConstant, TurbofanStaticAssert,
    Uint32Constant, Uint32ToNumber, Uint32ToUint8Clamped, UnsafeFloat64ToHoleyFloat64, UnsafeFloat64ToInt32,
    UnsafeHoleyFloat64ToFloat64, UnsafeHoleyFloat64ToInt32, UnsafeInt32ToUint32, UnsafeNumberOrOddballToFloat64,
    UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64,
    UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag, UnwrapStringWrapper,
    UpdateJSArrayLength, ValueNode, VirtualObject, WeakMapPrototypeGet,
};
use crate::src::maglev::maglev_regalloc::RegallocLoopInfo;
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
use crate::src::objects::objects::{KeyEqualSafe, ObjectHasher};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::union::UnionCppHeapExternalObject;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::ZoneVectorVariable;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement, EqualElementAbort, EqualElementAllocateElementsArray, EqualElementAllocationBlock,
    EqualElementArgumentsElements, EqualElementArgumentsLength, EqualElementAssertEscapeAnalysisElided,
    EqualElementAssertInt32, EqualElementAssertPeeled, EqualElementAssertRangeFloat64, EqualElementAssertRangeInt32,
    EqualElementAssumeMap, EqualElementAssumeType, EqualElementBigIntBinaryOperation, EqualElementBigIntCompare,
    EqualElementBigIntNegate, EqualElementBlockIndex, EqualElementBranchIfFloat64Compare,
    EqualElementBranchIfFloat64IsHole, EqualElementBranchIfFloat64IsUndefinedOrHole,
    EqualElementBranchIfFloat64ToBooleanTrue, EqualElementBranchIfHoleyFloat64ToBooleanTrue,
    EqualElementBranchIfInt32BitwiseAndNonZero, EqualElementBranchIfInt32Compare,
    EqualElementBranchIfInt32ToBooleanTrue, EqualElementBranchIfIntPtrToBooleanTrue, EqualElementBranchIfJSReceiver,
    EqualElementBranchIfReferenceEqual, EqualElementBranchIfRootConstant, EqualElementBranchIfSmi,
    EqualElementBranchIfToBooleanTrue, EqualElementBranchIfTypedArrayBounds, EqualElementBranchIfUint32Compare,
    EqualElementBranchIfUndefinedOrNull, EqualElementBranchIfUndetectable, EqualElementBuiltinStringFromCharCode,
    EqualElementBuiltinStringPrototypeCharCodeOrCodePointAt, EqualElementCall, EqualElementCallBuiltin,
    EqualElementCallForwardVarargs, EqualElementCallKnownApiFunction, EqualElementCallKnownBuiltin,
    EqualElementCallKnownJSFunction, EqualElementCallRuntime, EqualElementCallSelf, EqualElementCallWithArrayLike,
    EqualElementCallWithSpread, EqualElementChangeFloat64ToHoleyFloat64, EqualElementChangeInt32ToFloat64,
    EqualElementChangeInt32ToHoleyFloat64, EqualElementChangeIntPtrToFloat64, EqualElementChangeUint32ToFloat64,
    EqualElementChangeUint32ToHoleyFloat64, EqualElementCheckCacheIndicesNotCleared, EqualElementCheckConstructResult,
    EqualElementCheckDerivedConstructResult, EqualElementCheckDetectableCallable, EqualElementCheckDynamicValue,
    EqualElementCheckFloat64IsSmi, EqualElementCheckFloat64SameValue, EqualElementCheckHeapObject,
    EqualElementCheckHoleyFloat64IsSmi, EqualElementCheckHoleyFloat64NotHoleOrUndefined,
    EqualElementCheckHomomorphicMap, EqualElementCheckInstanceType, EqualElementCheckInt32Condition,
    EqualElementCheckInt32IsSmi, EqualElementCheckIntPtrIsSmi, EqualElementCheckJSDataViewBounds,
    EqualElementCheckJSReceiverOrNullOrUndefined, EqualElementCheckMaglevType, EqualElementCheckMaps,
    EqualElementCheckMapsWithAlreadyLoadedMap, EqualElementCheckMapsWithMigration,
    EqualElementCheckMapsWithMigrationAndDeopt, EqualElementCheckNotHole, EqualElementCheckNotUndefined,
    EqualElementCheckNumber, EqualElementCheckSmi, EqualElementCheckString, EqualElementCheckStringOrOddball,
    EqualElementCheckStringOrStringWrapper, EqualElementCheckSymbol, EqualElementCheckTypedArrayBounds,
    EqualElementCheckTypedArrayValid, EqualElementCheckUint32IsSmi, EqualElementCheckValue,
    EqualElementCheckValueEqualsInt32, EqualElementCheckValueEqualsString, EqualElementCheckedFloat64ToInt32,
    EqualElementCheckedFloat64ToSmiSizedInt32, EqualElementCheckedFloat64ToUint32,
    EqualElementCheckedHoleyFloat64ToFloat64, EqualElementCheckedHoleyFloat64ToInt32,
    EqualElementCheckedHoleyFloat64ToSmiSizedInt32, EqualElementCheckedHoleyFloat64ToUint32,
    EqualElementCheckedInt32ToUint32, EqualElementCheckedIntPtrToInt32, EqualElementCheckedIntPtrToUint32,
    EqualElementCheckedInternalizedString, EqualElementCheckedNumberOrOddballToFloat64,
    EqualElementCheckedNumberOrOddballToHoleyFloat64, EqualElementCheckedNumberOrOddballToUint8Clamped,
    EqualElementCheckedNumberToFloat64, EqualElementCheckedNumberToInt32, EqualElementCheckedObjectToIndex,
    EqualElementCheckedSmiDecrement, EqualElementCheckedSmiIncrement, EqualElementCheckedSmiSizedInt32,
    EqualElementCheckedSmiTagFloat64, EqualElementCheckedSmiTagHoleyFloat64, EqualElementCheckedSmiTagInt32,
    EqualElementCheckedSmiTagIntPtr, EqualElementCheckedSmiTagUint32, EqualElementCheckedSmiUntag,
    EqualElementCheckedUint32ToInt32, EqualElementCheckpointedJump, EqualElementConsStringMap,
    EqualElementConstantGapMove, EqualElementConstruct, EqualElementConstructForwardVarargs,
    EqualElementConstructWithSpread, EqualElementConvertHoleToUndefined, EqualElementConvertReceiver,
    EqualElementCreateArrayLiteral, EqualElementCreateClosure, EqualElementCreateFastArrayElements,
    EqualElementCreateFunctionContext, EqualElementCreateObjectLiteral, EqualElementCreateRegExpLiteral,
    EqualElementCreateShallowArrayLiteral, EqualElementCreateShallowObjectLiteral, EqualElementDead,
    EqualElementDeadValue, EqualElementDebugBreak, EqualElementDefineKeyedOwnGeneric,
    EqualElementDefineNamedOwnGeneric, EqualElementDeleteProperty, EqualElementDeopt,
    EqualElementEnsureWritableFastElements, EqualElementExtendPropertiesBackingStore, EqualElementFastCreateClosure,
    EqualElementFloat64Abs, EqualElementFloat64Add, EqualElementFloat64Compare, EqualElementFloat64Constant,
    EqualElementFloat64CountLeadingZeros, EqualElementFloat64Divide, EqualElementFloat64Exponentiate,
    EqualElementFloat64Ieee754Binary, EqualElementFloat64Ieee754Unary, EqualElementFloat64Max, EqualElementFloat64Min,
    EqualElementFloat64Modulus, EqualElementFloat64Multiply, EqualElementFloat64Negate, EqualElementFloat64Round,
    EqualElementFloat64RoundToFloat32, EqualElementFloat64SameValue, EqualElementFloat64SpeculateSafeAdd,
    EqualElementFloat64Sqrt, EqualElementFloat64Subtract, EqualElementFloat64ToBoolean,
    EqualElementFloat64ToSilencedFloat64, EqualElementFloat64ToString, EqualElementFloat64ToTagged,
    EqualElementFloat64ToUint8Clamped, EqualElementForInNext, EqualElementForInPrepare, EqualElementFulfillPromise,
    EqualElementFunctionEntryStackCheck, EqualElementGapMove, EqualElementGeneratorRestoreRegister,
    EqualElementGeneratorStore, EqualElementGenericAdd, EqualElementGenericBitwiseAnd, EqualElementGenericBitwiseNot,
    EqualElementGenericBitwiseOr, EqualElementGenericBitwiseXor, EqualElementGenericDecrement,
    EqualElementGenericDivide, EqualElementGenericEqual, EqualElementGenericExponentiate,
    EqualElementGenericGreaterThan, EqualElementGenericGreaterThanOrEqual, EqualElementGenericIncrement,
    EqualElementGenericLessThan, EqualElementGenericLessThanOrEqual, EqualElementGenericModulus,
    EqualElementGenericMultiply, EqualElementGenericNegate, EqualElementGenericShiftLeft,
    EqualElementGenericShiftRight, EqualElementGenericShiftRightLogical, EqualElementGenericStrictEqual,
    EqualElementGenericSubtract, EqualElementGetContinuationPreservedEmbedderData, EqualElementGetIterator,
    EqualElementGetKeyedGeneric, EqualElementGetSecondReturnedValue, EqualElementGetTemplateObject,
    EqualElementHandleNoHeapWritesInterrupt, EqualElementHasInPrototypeChain, EqualElementHeapConstant,
    EqualElementHoleyFloat64Constant, EqualElementHoleyFloat64IsUndefinedOrHole, EqualElementHoleyFloat64ToTagged,
    EqualElementI32I32, EqualElementIdentity, EqualElementInitialValue, EqualElementInlinedAllocation_2,
    EqualElementInt32AbsWithOverflow, EqualElementInt32Add, EqualElementInt32AddWithOverflow,
    EqualElementInt32BitwiseAnd, EqualElementInt32BitwiseNot, EqualElementInt32BitwiseOr, EqualElementInt32BitwiseXor,
    EqualElementInt32Compare, EqualElementInt32Constant, EqualElementInt32CountLeadingZeros,
    EqualElementInt32Decrement, EqualElementInt32DecrementWithOverflow, EqualElementInt32Divide,
    EqualElementInt32DivideWithOverflow, EqualElementInt32Increment, EqualElementInt32IncrementWithOverflow,
    EqualElementInt32ModulusWithOverflow, EqualElementInt32Multiply, EqualElementInt32MultiplyOverflownBits,
    EqualElementInt32MultiplyWithOverflow, EqualElementInt32NegateWithOverflow, EqualElementInt32ShiftLeft,
    EqualElementInt32ShiftRight, EqualElementInt32ShiftRightLogical, EqualElementInt32Subtract,
    EqualElementInt32SubtractWithOverflow, EqualElementInt32ToBoolean, EqualElementInt32ToNumber,
    EqualElementInt32ToString, EqualElementInt32ToUint8Clamped, EqualElementIntPtrConstant,
    EqualElementIntPtrToBoolean, EqualElementIntPtrToNumber, EqualElementJump, EqualElementJumpLoop,
    EqualElementLoadContextSlot, EqualElementLoadContextSlotNoCells, EqualElementLoadDataViewByteLength,
    EqualElementLoadDataViewDataPointer, EqualElementLoadDictionaryField,
    EqualElementLoadDoubleConstantTypedArrayElement, EqualElementLoadDoubleDataViewElement,
    EqualElementLoadDoubleTypedArrayElement, EqualElementLoadEnumCacheLength, EqualElementLoadFixedArrayElement,
    EqualElementLoadFixedDoubleArrayElement, EqualElementLoadFloat64, EqualElementLoadGlobal,
    EqualElementLoadHoleyFixedDoubleArrayElement, EqualElementLoadInt32, EqualElementLoadInt32DataViewElement,
    EqualElementLoadNamedFromSuperGeneric, EqualElementLoadNamedGeneric,
    EqualElementLoadSignedIntConstantTypedArrayElement, EqualElementLoadSignedIntTypedArrayElement,
    EqualElementLoadTaggedFieldByFieldIndex, EqualElementLoadTaggedField_2, EqualElementLoadTypedArrayLength,
    EqualElementLoadUint32DataViewElement, EqualElementLoadUnsignedIntConstantTypedArrayElement,
    EqualElementLoadUnsignedIntTypedArrayElement, EqualElementLogicalNot, EqualElementMajorGCForCompilerTesting,
    EqualElementMapPrototypeGet, EqualElementMapPrototypeGetInt32Key, EqualElementMaybeGrowFastElements,
    EqualElementMemoryAddress, EqualElementMigrateMapIfNeeded, EqualElementNewConsString, EqualElementNone,
    EqualElementNumberToString, EqualElementObjectField, EqualElementObjectIsArray, EqualElementPhi,
    EqualElementProcessWasmArgument, EqualElementReduceInterruptBudgetForLoop,
    EqualElementReduceInterruptBudgetForReturn, EqualElementRegisterInput, EqualElementRestLength, EqualElementRetain,
    EqualElementReturn, EqualElementReturnedValue, EqualElementRootConstant,
    EqualElementSetContinuationPreservedEmbedderData, EqualElementSetKeyedGeneric, EqualElementSetNamedGeneric,
    EqualElementSetPendingMessage, EqualElementSetPrototypeHas, EqualElementSmiConstant, EqualElementSmiToString,
    EqualElementStoreContextSlotWithWriteBarrier, EqualElementStoreDoubleConstantTypedArrayElement,
    EqualElementStoreDoubleDataViewElement, EqualElementStoreDoubleTypedArrayElement,
    EqualElementStoreFixedArrayElementNoWriteBarrier, EqualElementStoreFixedArrayElementWithWriteBarrier,
    EqualElementStoreFixedDoubleArrayElement, EqualElementStoreFixedDoubleArrayHole,
    EqualElementStoreFixedHoleyDoubleArrayElement, EqualElementStoreFloat64, EqualElementStoreFloat64ContextCell,
    EqualElementStoreGlobal, EqualElementStoreInArrayLiteralGeneric, EqualElementStoreInt32,
    EqualElementStoreInt32ContextCell, EqualElementStoreInt32DataViewElement,
    EqualElementStoreIntConstantTypedArrayElement, EqualElementStoreIntTypedArrayElement, EqualElementStoreMap,
    EqualElementStoreSmiContextCell, EqualElementStoreTaggedFieldNoWriteBarrier,
    EqualElementStoreTaggedFieldWithWriteBarrier, EqualElementStoreTrustedPointerFieldWithWriteBarrier,
    EqualElementStringAt, EqualElementStringConcat, EqualElementStringEqual, EqualElementStringIndexOf,
    EqualElementStringLength, EqualElementStringLocaleCompareIntl, EqualElementStringSlice,
    EqualElementStringSubstring, EqualElementStringTagged, EqualElementStringV, EqualElementSwitch,
    EqualElementTaggedCountLeadingZeros, EqualElementTaggedEqual, EqualElementTaggedIndexConstant,
    EqualElementTaggedNotEqual, EqualElementTestInstanceOf, EqualElementTestTypeOf, EqualElementTestUndetectable,
    EqualElementThrow, EqualElementThrowIfNotCallable, EqualElementThrowIfNotSuperConstructor,
    EqualElementThrowReferenceErrorIfTdzHole, EqualElementThrowSuperAlreadyCalledIfNotTdzHole,
    EqualElementThrowSuperNotCalledIfTdzHole, EqualElementToBoolean, EqualElementToBooleanLogicalNot,
    EqualElementToName, EqualElementToNumberOrNumeric, EqualElementToObject, EqualElementToString,
    EqualElementTransitionAndStoreArrayElement, EqualElementTransitionElementsKind,
    EqualElementTransitionElementsKindOrCheckMap, EqualElementTrap, EqualElementTruncateCheckedNumberAsSafeIntToInt32,
    EqualElementTruncateCheckedNumberOrOddballToInt32, EqualElementTruncateFloat64AsSafeIntToInt32,
    EqualElementTruncateFloat64ToInt32, EqualElementTruncateHoleyFloat64AsSafeIntToInt32,
    EqualElementTruncateHoleyFloat64ToInt32, EqualElementTruncateUint32ToInt32,
    EqualElementTruncateUnsafeNumberAsSafeIntToInt32, EqualElementTruncateUnsafeNumberOrOddballToInt32,
    EqualElementTrustedConstant, EqualElementTurbofanStaticAssert, EqualElementU32, EqualElementUint32Constant,
    EqualElementUint32ToNumber, EqualElementUint32ToUint8Clamped, EqualElementUnsafeFloat64ToHoleyFloat64,
    EqualElementUnsafeFloat64ToInt32, EqualElementUnsafeHoleyFloat64ToFloat64, EqualElementUnsafeHoleyFloat64ToInt32,
    EqualElementUnsafeInt32ToUint32, EqualElementUnsafeNumberOrOddballToFloat64,
    EqualElementUnsafeNumberOrOddballToHoleyFloat64, EqualElementUnsafeNumberToFloat64,
    EqualElementUnsafeSmiTagFloat64, EqualElementUnsafeSmiTagHoleyFloat64, EqualElementUnsafeSmiTagInt32,
    EqualElementUnsafeSmiTagIntPtr, EqualElementUnsafeSmiTagUint32, EqualElementUnsafeSmiUntag,
    EqualElementUnwrapStringWrapper, EqualElementUpdateJSArrayLength, EqualElementWasmCodePointer,
    EqualElementWeakMapPrototypeGet, HashElementBasePage, HashElementBlockIndex, HashElementHashEqHash,
    HashElementHashEqHash_10, HashElementHashEqHash_15, HashElementHashEqHash_16, HashElementHashEqHash_17,
    HashElementHashEqHash_18, HashElementHashEqHash_19, HashElementHashEqHash_20, HashElementHashEqHash_21,
    HashElementHashEqHash_22, HashElementHashEqHash_23, HashElementHashEqHash_24, HashElementHashEqHash_25,
    HashElementHashEqHash_4, HashElementHashEqHash_5, HashElementHashEqHash_6, HashElementHashEqHash_7,
    HashElementHashEqHash_8, HashElementHashEqHash_9, HashElementI32Hash, HashElementMemoryAddress,
    HashElementMutablePage, HashElementNone, HashElementObjectField, HashElementObjectHasher, HashElementOpIndexHash,
    HashElementOpIndexPairHash, HashElementStringHash, HashElementString_2, HashElementU32, HashElementUsizeHash,
    HashElementWasmCodePointer, HashKeyAbort, HashKeyAllocateElementsArray, HashKeyAllocateOp, HashKeyAllocationBlock,
    HashKeyArgumentsElements, HashKeyArgumentsLength, HashKeyAssertInt32, HashKeyAssertPeeled,
    HashKeyAssertRangeFloat64, HashKeyAssertRangeInt32, HashKeyAssumeMap, HashKeyAssumeType, HashKeyAstRawString,
    HashKeyBasePage, HashKeyBasicBlock, HashKeyBasicBlock_2, HashKeyBigIntBinaryOperation, HashKeyBigIntCompare,
    HashKeyBigIntNegate, HashKeyBlock, HashKeyBlockIndex, HashKeyBranchIfFloat64Compare, HashKeyBranchIfFloat64IsHole,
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
    HashKeyStoreTrustedPointerFieldWithWriteBarrier, HashKeyStr, HashKeyStringAt, HashKeyStringConcat,
    HashKeyStringEqual, HashKeyStringIndexOf, HashKeyStringLength, HashKeyStringLocaleCompareIntl, HashKeyStringSlice,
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
    HashKeyTruncateUnsafeNumberOrOddballToInt32, HashKeyTrustedConstant, HashKeyTurbofanStaticAssert, HashKeyU32,
    HashKeyUint32Constant, HashKeyUint32ToNumber, HashKeyUint32ToUint8Clamped, HashKeyUnsafeFloat64ToHoleyFloat64,
    HashKeyUnsafeFloat64ToInt32, HashKeyUnsafeHoleyFloat64ToFloat64, HashKeyUnsafeHoleyFloat64ToInt32,
    HashKeyUnsafeInt32ToUint32, HashKeyUnsafeNumberOrOddballToFloat64, HashKeyUnsafeNumberOrOddballToHoleyFloat64,
    HashKeyUnsafeNumberToFloat64, HashKeyUnsafeSmiTagFloat64, HashKeyUnsafeSmiTagHoleyFloat64,
    HashKeyUnsafeSmiTagInt32, HashKeyUnsafeSmiTagIntPtr, HashKeyUnsafeSmiTagUint32, HashKeyUnsafeSmiUntag,
    HashKeyUnwrapStringWrapper, HashKeyUpdateJSArrayLength, HashKeyUsize, HashKeyValueNode, HashKeyVirtualObject,
    HashKeyVirtualObject_2, HashKeyWasmCodePointer, HashKeyWeakMapPrototypeGet, MapSlotPolicyU8, MapSlotPolicyVariable,
    MapSlotTypeU8, MapSlotTypeVariable, is_destruction_trivial, map_slot_policy, map_slot_type, pair_const_first,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetEmplaceDecomposableValueNodePtrFlatHashSetPolicy, RawHashSetIteratorI32FlatHashSetPolicy,
    RawHashSetIteratorValueNodePtrFlatHashSetPolicy,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashOpIndex, HashWithSeed};

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct AlignedType4 {
    /// When alignment is sufficient for the allocated memory to store pointers,
    /// include a pointer member so that swisstable backing arrays end up in the
    /// pointer-containing partition for heap partitioning.
    pub pointer: i8,
}

/// A helper function for implementing apply() in map policies.
pub unsafe fn decompose_pair_str(
    f: EqualElement<*const i8, StringEq>,
    p: *mut PairStringBasicStringConstHeapEntry,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    f.call_str(pair_const_first::<basic_string<i8>, *mut HeapEntry>(p), &raw const (*p).first, &raw mut (*p).second)
}

pub unsafe fn decompose_pair_heap_object(
    f: EqualElement<TaggedHeapObject, KeyEqualSafe>,
    p: *mut PairHeapObjectTaggedConstHeapObject,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    f.call_heap_object(
        *pair_const_first::<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn decompose_pair_mutable_page(
    f: HashElementMutablePage,
    p: *mut pair<*mut MutablePage, UniquePtrTypedSlots>,
) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    f.call_mutable_page_mutable_page_ptr(
        *pair_const_first::<*mut MutablePage, UniquePtrTypedSlots>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn decompose_pair_object_hasher(
    f: HashElementObjectHasher,
    p: *mut PairHeapObjectTaggedConstHeapObject,
) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    f.call_heap_object_heap_object(
        *pair_const_first::<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

/// A helper function for implementing apply() in set policies.
pub unsafe fn decompose_value_string(f: EqualElementStringTagged, arg: *mut Tagged<String>) -> bool {
    let key = arg as *const Tagged<String>;
    f.call_key_equal_safe(*key, arg)
}

pub unsafe fn decompose_value_i32(f: *mut HashElementI32Hash, arg: *mut i32) -> usize {
    let key = arg as *const i32;
    HashElementI32Hash::call_i32_i32_ref(f, *key, arg)
}

pub unsafe fn decompose_value_u32(f: *mut HashElementU32, arg: *mut u32) -> usize {
    let key = arg as *const u32;
    HashElementU32::call_u32_u32_ref(f, *key, arg)
}

pub unsafe fn decompose_value_object_hasher_string(f: HashElementObjectHasher, arg: *mut Tagged<String>) -> usize {
    let key = arg as *const Tagged<String>;
    f.call_string(*key, arg)
}

pub unsafe fn decompose_value_object_hasher_js_object(
    f: HashElementObjectHasher,
    arg: *mut TaggedUnion<UnionCppHeapExternalObject>,
) -> usize {
    let key = arg as *const TaggedUnion<UnionCppHeapExternalObject>;
    f.call_js_object_js_object(*key, arg)
}

pub unsafe fn decompose_value_insert_slot(
    f: *mut InsertSlot,
    arg: *mut i32,
) -> pair<RawHashSetIteratorI32FlatHashSetPolicy, bool> {
    let key = arg as *const i32;
    InsertSlot::call(f, key, arg)
}

pub unsafe fn decompose_value_emplace_decomposable(
    f: *mut RawHashSetEmplaceDecomposableValueNodePtrFlatHashSetPolicy,
    arg: *const *mut Phi,
) -> pair<RawHashSetIteratorValueNodePtrFlatHashSetPolicy, bool> {
    let key = arg;
    RawHashSetEmplaceDecomposableValueNodePtrFlatHashSetPolicy::call_value_node(f, key, arg)
}

/// Whether pair<const K, V> and pair<K, V> are layout-compatible. If they are,
/// then it is safe to store them in a union and read from either.
pub const IS_LAYOUT_COMPATIBLE_VALUE: bool = true;

impl MapSlotPolicyU8 {
    #[inline]
    pub unsafe fn element(slot: *mut MapSlotTypeU8) -> *mut PairU32ConstU8 { &raw mut (*slot).value }

    #[inline]
    pub unsafe fn element_2(slot: *const MapSlotTypeU8) -> *const PairU32ConstU8 { &raw const (*slot).value }

    #[inline]
    pub unsafe fn key(slot: *const MapSlotTypeU8) -> *const u32 {
        if IS_LAYOUT_COMPATIBLE_VALUE { (*slot).key() } else { &raw const (*slot).value.first }
    }

    #[inline]
    pub unsafe fn construct_ptr_u32(
        alloc_: *mut allocator<PairU32ConstU8>,
        slot: *mut MapSlotTypeU8,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<*mut u32>,
        args_5: *mut tuple_5,
    ) {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<PairU32ConstU8>>::construct_u32_pair_allocator_ref(
                *alloc_,
                (*slot).mutable_value(),
                *args,
                *args_4,
                *args_5,
            );
        } else {
            allocator_traits::<allocator<PairU32ConstU8>>::construct_u32_pair_allocator_ref(
                *alloc_,
                &raw mut (*slot).value,
                *args,
                *args_4,
                *args_5,
            );
        }
    }

    /// Construct this slot by moving from another slot.
    #[inline]
    pub unsafe fn construct(
        alloc_: *mut allocator<PairU32ConstU8>,
        slot: *mut MapSlotTypeU8,
        other: *mut MapSlotTypeU8,
    ) {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<PairU32ConstU8>>::construct_ref_4::<
                allocator<PairU32ConstU8>,
                PairU32ConstU8,
                *mut PairU32ConstU8,
                0,
                { INLINE_SIZE_8 },
            >(*alloc_, (*slot).mutable_value(), (*other).mutable_value());
        } else {
            allocator_traits::<allocator<PairU32ConstU8>>::construct_ref_4::<
                allocator<PairU32ConstU8>,
                PairU32ConstU8,
                *mut PairU32ConstU8,
                0,
                { INLINE_SIZE_8 },
            >(*alloc_, &raw mut (*slot).value, &raw mut (*other).value);
        }
    }
}

impl MapSlotPolicyVariable {
    #[inline]
    pub unsafe fn destroy_block_index(
        alloc_: *mut ZoneAllocator<PairBlockIndex>,
        slot: *mut MapSlotTypeVariable,
    ) -> integral_constant<bool> {
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<PairBlockIndex>>::destroy_block_index(alloc_, (*slot).mutable_value());
        } else {
            allocator_traits::<ZoneAllocator<PairBlockIndex>>::destroy_block_index(alloc_, &raw mut (*slot).value);
        }
        is_destruction_trivial()
    }

    #[inline]
    pub unsafe fn transfer_block_index(
        alloc_: *mut ZoneAllocator<PairBlockIndex>,
        new_slot: *mut MapSlotTypeVariable,
        old_slot: *mut MapSlotTypeVariable,
    ) -> integral_constant<bool> {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: integral_constant<bool> = rt::zeroed!(integral_constant<bool>);
        Self::emplace(new_slot);
        if is_relocatable.to_bool::<false>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder::<*mut PairBlockIndex>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<PairBlockIndex>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<PairBlockIndex>>::construct_ref_4::<
                *mut ZoneAllocator<PairBlockIndex>,
                PairBlockIndex,
                *mut PairBlockIndex,
                0,
                0,
            >(alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<ZoneAllocator<PairBlockIndex>>::construct_ref_4::<
                *mut ZoneAllocator<PairBlockIndex>,
                PairBlockIndex,
                *mut PairBlockIndex,
                0,
                0,
            >(alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        Self::destroy_block_index(alloc_, old_slot);
        is_relocatable
    }
}

impl map_slot_policy<u32, RegallocLoopInfo> {
    #[inline]
    pub unsafe fn transfer_u32(
        alloc_: *mut AllocatorU32PairRegallocLoopInfo,
        new_slot: *mut map_slot_type<u32, RegallocLoopInfo>,
        old_slot: *mut map_slot_type<u32, RegallocLoopInfo>,
    ) -> integral_constant<bool> {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: integral_constant<bool> = rt::zeroed!(integral_constant<bool>);
        Self::emplace(new_slot);
        if is_relocatable.to_bool::<false>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder::<*mut pair<u32, RegallocLoopInfo>>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<u32, RegallocLoopInfo>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<AllocatorU32PairRegallocLoopInfo>::construct_ref_4::<
                AllocatorU32PairRegallocLoopInfo,
                pair<u32, RegallocLoopInfo>,
                *mut pair<u32, RegallocLoopInfo>,
                0,
                0,
            >(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<AllocatorU32PairRegallocLoopInfo>::construct_ref_4::<
                AllocatorU32PairRegallocLoopInfo,
                pair<u32, RegallocLoopInfo>,
                *mut pair<u32, RegallocLoopInfo>,
                0,
                0,
            >(*alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        is_relocatable
    }
}

impl HashElementHashEqHash_15 {
    #[inline]
    pub unsafe fn call_mutrtcvoid(this: *const Self, key: *const *mut rt::c_void) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_mutrtcvoid(
            HashEqHash::<*mut Isolate> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

impl HashElementHashEqHash_22 {
    #[inline]
    pub unsafe fn call_abort(this: *const Self, key: *mut Abort) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_abort(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_allocate_elements_array(this: *const Self, key: *mut AllocateElementsArray) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_allocate_elements_array(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_allocation_block(this: *const Self, key: *mut AllocationBlock) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_allocation_block(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_arguments_elements(this: *const Self, key: *mut ArgumentsElements) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_arguments_elements(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_arguments_length(this: *const Self, key: *mut ArgumentsLength) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_arguments_length(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_assert_escape_analysis_elided(this: *const Self, key: *mut AssertEscapeAnalysisElided) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_assert_escape_analysis_elided(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_assert_int32(this: *const Self, key: *mut AssertInt32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_assert_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_assert_peeled(this: *const Self, key: *mut AssertPeeled) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_assert_peeled(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_assert_range_float64(this: *const Self, key: *mut AssertRangeFloat64) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_assert_range_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_assert_range_int32(this: *const Self, key: *mut AssertRangeInt32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_assert_range_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_assume_map(this: *const Self, key: *mut AssumeMap) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_assume_map(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_assume_type(this: *const Self, key: *mut AssumeType) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_assume_type(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_bigint_binary_operation(this: *const Self, key: *mut BigIntBinaryOperation) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_bigint_binary_operation(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_bigint_compare(this: *const Self, key: *mut BigIntCompare) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_bigint_compare(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_bigint_negate(this: *const Self, key: *mut BigIntNegate) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_bigint_negate(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_branch_if_float64_compare(this: *const Self, key: *mut BranchIfFloat64Compare) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_branch_if_float64_compare(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_branch_if_float64_is_hole(this: *const Self, key: *mut BranchIfFloat64IsHole) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_branch_if_float64_is_hole(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_branch_if_float64_is_undefined_or_hole(
        this: *const Self,
        key: *mut BranchIfFloat64IsUndefinedOrHole,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_branch_if_float64_is_undefined_or_hole(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_branch_if_float64_to_boolean_true(
        this: *const Self,
        key: *mut BranchIfFloat64ToBooleanTrue,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_branch_if_float64_to_boolean_true(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_branch_if_holey_float64_to_boolean_true(
        this: *const Self,
        key: *mut BranchIfHoleyFloat64ToBooleanTrue,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_branch_if_holey_float64_to_boolean_true(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_branch_if_int32_bitwise_and_non_zero(
        this: *const Self,
        key: *mut BranchIfInt32BitwiseAndNonZero,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_branch_if_int32_bitwise_and_non_zero(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_branch_if_int32_compare(this: *const Self, key: *mut BranchIfInt32Compare) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_branch_if_int32_compare(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_branch_if_int32_to_boolean_true(
        this: *const Self,
        key: *mut BranchIfInt32ToBooleanTrue,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_branch_if_int32_to_boolean_true(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_branch_if_int_ptr_to_boolean_true(
        this: *const Self,
        key: *mut BranchIfIntPtrToBooleanTrue,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_branch_if_int_ptr_to_boolean_true(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_branch_if_js_receiver(this: *const Self, key: *mut BranchIfJSReceiver) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_branch_if_js_receiver(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_branch_if_reference_equal(this: *const Self, key: *mut BranchIfReferenceEqual) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_branch_if_reference_equal(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_branch_if_root_constant(this: *const Self, key: *mut BranchIfRootConstant) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_branch_if_root_constant(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_branch_if_smi(this: *const Self, key: *mut BranchIfSmi) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_branch_if_smi(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_branch_if_to_boolean_true(this: *const Self, key: *mut BranchIfToBooleanTrue) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_branch_if_to_boolean_true(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_branch_if_typed_array_bounds(this: *const Self, key: *mut BranchIfTypedArrayBounds) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_branch_if_typed_array_bounds(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_branch_if_uint32_compare(this: *const Self, key: *mut BranchIfUint32Compare) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_branch_if_uint32_compare(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_branch_if_undefined_or_null(this: *const Self, key: *mut BranchIfUndefinedOrNull) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_branch_if_undefined_or_null(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_branch_if_undetectable(this: *const Self, key: *mut BranchIfUndetectable) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_branch_if_undetectable(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_builtin_string_from_char_code(this: *const Self, key: *mut BuiltinStringFromCharCode) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_builtin_string_from_char_code(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_builtin_string_prototype_char_code_or_code_point_at(
        this: *const Self,
        key: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_builtin_string_prototype_char_code_or_code_point_at(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_call(this: *const Self, key: *mut Call) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_call(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_call_builtin(this: *const Self, key: *mut CallBuiltin) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_call_builtin(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_call_forward_varargs(this: *const Self, key: *mut CallForwardVarargs) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_call_forward_varargs(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_call_known_api_function(this: *const Self, key: *mut CallKnownApiFunction) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_call_known_api_function(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_call_known_builtin(this: *const Self, key: *mut CallKnownBuiltin) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_call_known_builtin(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_call_known_js_function(this: *const Self, key: *mut CallKnownJSFunction) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_call_known_js_function(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_call_runtime(this: *const Self, key: *mut CallRuntime) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_call_runtime(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_call_self(this: *const Self, key: *mut CallSelf) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_call_self(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_call_with_array_like(this: *const Self, key: *mut CallWithArrayLike) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_call_with_array_like(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_call_with_spread(this: *const Self, key: *mut CallWithSpread) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_call_with_spread(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_change_float64_to_holey_float64(
        this: *const Self,
        key: *mut ChangeFloat64ToHoleyFloat64,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_change_float64_to_holey_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_change_int32_to_float64(this: *const Self, key: *mut ChangeInt32ToFloat64) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_change_int32_to_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_change_int32_to_holey_float64(this: *const Self, key: *mut ChangeInt32ToHoleyFloat64) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_change_int32_to_holey_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_change_int_ptr_to_float64(this: *const Self, key: *mut ChangeIntPtrToFloat64) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_change_int_ptr_to_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_change_uint32_to_float64(this: *const Self, key: *mut ChangeUint32ToFloat64) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_change_uint32_to_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_change_uint32_to_holey_float64(
        this: *const Self,
        key: *mut ChangeUint32ToHoleyFloat64,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_change_uint32_to_holey_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_cache_indices_not_cleared(
        this: *const Self,
        key: *mut CheckCacheIndicesNotCleared,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_cache_indices_not_cleared(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_construct_result(this: *const Self, key: *mut CheckConstructResult) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_construct_result(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_derived_construct_result(
        this: *const Self,
        key: *mut CheckDerivedConstructResult,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_derived_construct_result(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_detectable_callable(this: *const Self, key: *mut CheckDetectableCallable) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_detectable_callable(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_dynamic_value(this: *const Self, key: *mut CheckDynamicValue) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_dynamic_value(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_float64_is_smi(this: *const Self, key: *mut CheckFloat64IsSmi) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_float64_is_smi(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_float64_same_value(this: *const Self, key: *mut CheckFloat64SameValue) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_float64_same_value(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_heap_object(this: *const Self, key: *mut CheckHeapObject) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_heap_object(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_holey_float64_is_smi(this: *const Self, key: *mut CheckHoleyFloat64IsSmi) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_holey_float64_is_smi(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_holey_float64_not_hole_or_undefined(
        this: *const Self,
        key: *mut CheckHoleyFloat64NotHoleOrUndefined,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_holey_float64_not_hole_or_undefined(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_homomorphic_map(this: *const Self, key: *mut CheckHomomorphicMap) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_homomorphic_map(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_instance_type(this: *const Self, key: *mut CheckInstanceType) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_instance_type(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_int32_condition(this: *const Self, key: *mut CheckInt32Condition) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_int32_condition(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_int32_is_smi(this: *const Self, key: *mut CheckInt32IsSmi) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_int32_is_smi(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_int_ptr_is_smi(this: *const Self, key: *mut CheckIntPtrIsSmi) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_int_ptr_is_smi(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_js_data_view_bounds(this: *const Self, key: *mut CheckJSDataViewBounds) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_js_data_view_bounds(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_js_receiver_or_null_or_undefined(
        this: *const Self,
        key: *mut CheckJSReceiverOrNullOrUndefined,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_js_receiver_or_null_or_undefined(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_maglev_type(this: *const Self, key: *mut CheckMaglevType) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_maglev_type(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_maps(this: *const Self, key: *mut CheckMaps) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_maps(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_maps_with_already_loaded_map(
        this: *const Self,
        key: *mut CheckMapsWithAlreadyLoadedMap,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_maps_with_already_loaded_map(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_maps_with_migration(this: *const Self, key: *mut CheckMapsWithMigration) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_maps_with_migration(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_maps_with_migration_and_deopt(
        this: *const Self,
        key: *mut CheckMapsWithMigrationAndDeopt,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_maps_with_migration_and_deopt(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_not_hole(this: *const Self, key: *mut CheckNotHole) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_not_hole(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_not_undefined(this: *const Self, key: *mut CheckNotUndefined) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_not_undefined(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_number(this: *const Self, key: *mut CheckNumber) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_number(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_smi(this: *const Self, key: *mut CheckSmi) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_smi(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_string(this: *const Self, key: *mut CheckString) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_string(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_string_or_oddball(this: *const Self, key: *mut CheckStringOrOddball) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_string_or_oddball(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_string_or_string_wrapper(
        this: *const Self,
        key: *mut CheckStringOrStringWrapper,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_string_or_string_wrapper(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_symbol(this: *const Self, key: *mut CheckSymbol) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_symbol(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_typed_array_bounds(this: *const Self, key: *mut CheckTypedArrayBounds) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_typed_array_bounds(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_typed_array_valid(this: *const Self, key: *mut CheckTypedArrayValid) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_typed_array_valid(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_uint32_is_smi(this: *const Self, key: *mut CheckUint32IsSmi) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_uint32_is_smi(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_value(this: *const Self, key: *mut CheckValue) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_value(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_value_equals_int32(this: *const Self, key: *mut CheckValueEqualsInt32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_value_equals_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_check_value_equals_string(this: *const Self, key: *mut CheckValueEqualsString) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_check_value_equals_string(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_float64_to_int32(this: *const Self, key: *mut CheckedFloat64ToInt32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_float64_to_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_float64_to_smi_sized_int32(
        this: *const Self,
        key: *mut CheckedFloat64ToSmiSizedInt32,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_float64_to_smi_sized_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_float64_to_uint32(this: *const Self, key: *mut CheckedFloat64ToUint32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_float64_to_uint32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_holey_float64_to_float64(
        this: *const Self,
        key: *mut CheckedHoleyFloat64ToFloat64,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_holey_float64_to_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_holey_float64_to_int32(
        this: *const Self,
        key: *mut CheckedHoleyFloat64ToInt32,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_holey_float64_to_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_holey_float64_to_smi_sized_int32(
        this: *const Self,
        key: *mut CheckedHoleyFloat64ToSmiSizedInt32,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_holey_float64_to_smi_sized_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_holey_float64_to_uint32(
        this: *const Self,
        key: *mut CheckedHoleyFloat64ToUint32,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_holey_float64_to_uint32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_int32_to_uint32(this: *const Self, key: *mut CheckedInt32ToUint32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_int32_to_uint32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_int_ptr_to_int32(this: *const Self, key: *mut CheckedIntPtrToInt32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_int_ptr_to_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_int_ptr_to_uint32(this: *const Self, key: *mut CheckedIntPtrToUint32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_int_ptr_to_uint32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_internalized_string(this: *const Self, key: *mut CheckedInternalizedString) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_internalized_string(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_number_or_oddball_to_float64(
        this: *const Self,
        key: *mut CheckedNumberOrOddballToFloat64,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_number_or_oddball_to_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_number_or_oddball_to_holey_float64(
        this: *const Self,
        key: *mut CheckedNumberOrOddballToHoleyFloat64,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_number_or_oddball_to_holey_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_number_or_oddball_to_uint8_clamped(
        this: *const Self,
        key: *mut CheckedNumberOrOddballToUint8Clamped,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_number_or_oddball_to_uint8_clamped(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_number_to_float64(this: *const Self, key: *mut CheckedNumberToFloat64) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_number_to_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_number_to_int32(this: *const Self, key: *mut CheckedNumberToInt32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_number_to_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_object_to_index(this: *const Self, key: *mut CheckedObjectToIndex) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_object_to_index(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_smi_decrement(this: *const Self, key: *mut CheckedSmiDecrement) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_smi_decrement(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_smi_increment(this: *const Self, key: *mut CheckedSmiIncrement) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_smi_increment(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_smi_sized_int32(this: *const Self, key: *mut CheckedSmiSizedInt32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_smi_sized_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_smi_tag_float64(this: *const Self, key: *mut CheckedSmiTagFloat64) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_smi_tag_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_smi_tag_holey_float64(this: *const Self, key: *mut CheckedSmiTagHoleyFloat64) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_smi_tag_holey_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_smi_tag_int32(this: *const Self, key: *mut CheckedSmiTagInt32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_smi_tag_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_smi_tag_int_ptr(this: *const Self, key: *mut CheckedSmiTagIntPtr) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_smi_tag_int_ptr(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_smi_tag_uint32(this: *const Self, key: *mut CheckedSmiTagUint32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_smi_tag_uint32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_smi_untag(this: *const Self, key: *mut CheckedSmiUntag) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_smi_untag(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checked_uint32_to_int32(this: *const Self, key: *mut CheckedUint32ToInt32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checked_uint32_to_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_checkpointed_jump(this: *const Self, key: *mut CheckpointedJump) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_checkpointed_jump(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_cons_string_map(this: *const Self, key: *mut ConsStringMap) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_cons_string_map(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_constant_gap_move(this: *const Self, key: *mut ConstantGapMove) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_constant_gap_move(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_construct(this: *const Self, key: *mut Construct) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_construct(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_construct_forward_varargs(this: *const Self, key: *mut ConstructForwardVarargs) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_construct_forward_varargs(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_construct_with_spread(this: *const Self, key: *mut ConstructWithSpread) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_construct_with_spread(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_convert_hole_to_undefined(this: *const Self, key: *mut ConvertHoleToUndefined) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_convert_hole_to_undefined(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_convert_receiver(this: *const Self, key: *mut ConvertReceiver) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_convert_receiver(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_create_array_literal(this: *const Self, key: *mut CreateArrayLiteral) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_create_array_literal(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_create_closure(this: *const Self, key: *mut CreateClosure) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_create_closure(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_create_fast_array_elements(this: *const Self, key: *mut CreateFastArrayElements) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_create_fast_array_elements(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_create_function_context(this: *const Self, key: *mut CreateFunctionContext) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_create_function_context(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_create_object_literal(this: *const Self, key: *mut CreateObjectLiteral) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_create_object_literal(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_create_regexp_literal(this: *const Self, key: *mut CreateRegExpLiteral) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_create_regexp_literal(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_create_shallow_array_literal(this: *const Self, key: *mut CreateShallowArrayLiteral) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_create_shallow_array_literal(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_create_shallow_object_literal(this: *const Self, key: *mut CreateShallowObjectLiteral) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_create_shallow_object_literal(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_dead(this: *const Self, key: *mut Dead) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_dead(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_dead_value(this: *const Self, key: *mut DeadValue) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_dead_value(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_debug_break(this: *const Self, key: *mut DebugBreak) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_debug_break(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_define_keyed_own_generic(this: *const Self, key: *mut DefineKeyedOwnGeneric) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_define_keyed_own_generic(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_define_named_own_generic(this: *const Self, key: *mut DefineNamedOwnGeneric) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_define_named_own_generic(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_delete_property(this: *const Self, key: *mut DeleteProperty) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_delete_property(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_deopt(this: *const Self, key: *mut Deopt) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_deopt(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_ensure_writable_fast_elements(this: *const Self, key: *mut EnsureWritableFastElements) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_ensure_writable_fast_elements(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_extend_properties_backing_store(
        this: *const Self,
        key: *mut ExtendPropertiesBackingStore,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_extend_properties_backing_store(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_fast_create_closure(this: *const Self, key: *mut FastCreateClosure) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_fast_create_closure(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_abs(this: *const Self, key: *mut Float64Abs) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_abs(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_add(this: *const Self, key: *mut Float64Add) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_add(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_compare(this: *const Self, key: *mut Float64Compare) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_compare(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_constant(this: *const Self, key: *mut Float64Constant) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_constant(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_count_leading_zeros(this: *const Self, key: *mut Float64CountLeadingZeros) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_count_leading_zeros(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_divide(this: *const Self, key: *mut Float64Divide) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_divide(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_exponentiate(this: *const Self, key: *mut Float64Exponentiate) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_exponentiate(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_ieee754_binary(this: *const Self, key: *mut Float64Ieee754Binary) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_ieee754_binary(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_ieee754_unary(this: *const Self, key: *mut Float64Ieee754Unary) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_ieee754_unary(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_max(this: *const Self, key: *mut Float64Max) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_max(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_min(this: *const Self, key: *mut Float64Min) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_min(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_modulus(this: *const Self, key: *mut Float64Modulus) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_modulus(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_multiply(this: *const Self, key: *mut Float64Multiply) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_multiply(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_negate(this: *const Self, key: *mut Float64Negate) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_negate(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_round(this: *const Self, key: *mut Float64Round) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_round(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_round_to_float32(this: *const Self, key: *mut Float64RoundToFloat32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_round_to_float32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_same_value(this: *const Self, key: *mut Float64SameValue) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_same_value(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_speculate_safe_add(this: *const Self, key: *mut Float64SpeculateSafeAdd) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_speculate_safe_add(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_sqrt(this: *const Self, key: *mut Float64Sqrt) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_sqrt(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_subtract(this: *const Self, key: *mut Float64Subtract) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_subtract(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_to_boolean(this: *const Self, key: *mut Float64ToBoolean) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_to_boolean(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_to_silenced_float64(this: *const Self, key: *mut Float64ToSilencedFloat64) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_to_silenced_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_to_string(this: *const Self, key: *mut Float64ToString) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_to_string(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_to_tagged(this: *const Self, key: *mut Float64ToTagged) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_to_tagged(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_float64_to_uint8_clamped(this: *const Self, key: *mut Float64ToUint8Clamped) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_float64_to_uint8_clamped(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_for_in_next(this: *const Self, key: *mut ForInNext) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_for_in_next(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_for_in_prepare(this: *const Self, key: *mut ForInPrepare) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_for_in_prepare(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_fulfill_promise(this: *const Self, key: *mut FulfillPromise) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_fulfill_promise(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_function_entry_stack_check(this: *const Self, key: *mut FunctionEntryStackCheck) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_function_entry_stack_check(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_gap_move(this: *const Self, key: *mut GapMove) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_gap_move(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generator_restore_register(this: *const Self, key: *mut GeneratorRestoreRegister) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generator_restore_register(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generator_store(this: *const Self, key: *mut GeneratorStore) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generator_store(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_add(this: *const Self, key: *mut GenericAdd) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_add(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_bitwise_and(this: *const Self, key: *mut GenericBitwiseAnd) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_bitwise_and(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_bitwise_not(this: *const Self, key: *mut GenericBitwiseNot) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_bitwise_not(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_bitwise_or(this: *const Self, key: *mut GenericBitwiseOr) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_bitwise_or(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_bitwise_xor(this: *const Self, key: *mut GenericBitwiseXor) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_bitwise_xor(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_decrement(this: *const Self, key: *mut GenericDecrement) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_decrement(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_divide(this: *const Self, key: *mut GenericDivide) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_divide(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_equal(this: *const Self, key: *mut GenericEqual) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_equal(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_exponentiate(this: *const Self, key: *mut GenericExponentiate) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_exponentiate(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_greater_than(this: *const Self, key: *mut GenericGreaterThan) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_greater_than(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_greater_than_or_equal(this: *const Self, key: *mut GenericGreaterThanOrEqual) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_greater_than_or_equal(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_increment(this: *const Self, key: *mut GenericIncrement) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_increment(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_less_than(this: *const Self, key: *mut GenericLessThan) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_less_than(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_less_than_or_equal(this: *const Self, key: *mut GenericLessThanOrEqual) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_less_than_or_equal(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_modulus(this: *const Self, key: *mut GenericModulus) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_modulus(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_multiply(this: *const Self, key: *mut GenericMultiply) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_multiply(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_negate(this: *const Self, key: *mut GenericNegate) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_negate(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_shift_left(this: *const Self, key: *mut GenericShiftLeft) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_shift_left(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_shift_right(this: *const Self, key: *mut GenericShiftRight) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_shift_right(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_shift_right_logical(this: *const Self, key: *mut GenericShiftRightLogical) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_shift_right_logical(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_strict_equal(this: *const Self, key: *mut GenericStrictEqual) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_strict_equal(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_generic_subtract(this: *const Self, key: *mut GenericSubtract) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_generic_subtract(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_get_continuation_preserved_embedder_data(
        this: *const Self,
        key: *mut GetContinuationPreservedEmbedderData,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_get_continuation_preserved_embedder_data(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_get_iterator(this: *const Self, key: *mut GetIterator) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_get_iterator(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_get_keyed_generic(this: *const Self, key: *mut GetKeyedGeneric) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_get_keyed_generic(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_get_second_returned_value(this: *const Self, key: *mut GetSecondReturnedValue) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_get_second_returned_value(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_get_template_object(this: *const Self, key: *mut GetTemplateObject) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_get_template_object(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_handle_no_heap_writes_interrupt(
        this: *const Self,
        key: *mut HandleNoHeapWritesInterrupt,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_handle_no_heap_writes_interrupt(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_has_in_prototype_chain(this: *const Self, key: *mut HasInPrototypeChain) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_has_in_prototype_chain(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_heap_constant(this: *const Self, key: *mut HeapConstant) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_heap_constant(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_holey_float64_constant(this: *const Self, key: *mut HoleyFloat64Constant) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_holey_float64_constant(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_holey_float64_is_undefined_or_hole(
        this: *const Self,
        key: *mut HoleyFloat64IsUndefinedOrHole,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_holey_float64_is_undefined_or_hole(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_holey_float64_to_tagged(this: *const Self, key: *mut HoleyFloat64ToTagged) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_holey_float64_to_tagged(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_identity(this: *const Self, key: *mut Identity) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_identity(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_initial_value(this: *const Self, key: *mut InitialValue) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_initial_value(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_inlined_allocation(this: *const Self, key: *mut InlinedAllocation) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_inlined_allocation(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_abs_with_overflow(this: *const Self, key: *mut Int32AbsWithOverflow) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_abs_with_overflow(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_add(this: *const Self, key: *mut Int32Add) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_add(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_add_with_overflow(this: *const Self, key: *mut Int32AddWithOverflow) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_add_with_overflow(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_bitwise_and(this: *const Self, key: *mut Int32BitwiseAnd) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_bitwise_and(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_bitwise_not(this: *const Self, key: *mut Int32BitwiseNot) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_bitwise_not(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_bitwise_or(this: *const Self, key: *mut Int32BitwiseOr) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_bitwise_or(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_bitwise_xor(this: *const Self, key: *mut Int32BitwiseXor) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_bitwise_xor(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_compare(this: *const Self, key: *mut Int32Compare) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_compare(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_constant(this: *const Self, key: *mut Int32Constant) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_constant(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_count_leading_zeros(this: *const Self, key: *mut Int32CountLeadingZeros) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_count_leading_zeros(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_decrement(this: *const Self, key: *mut Int32Decrement) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_decrement(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_decrement_with_overflow(this: *const Self, key: *mut Int32DecrementWithOverflow) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_decrement_with_overflow(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_divide(this: *const Self, key: *mut Int32Divide) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_divide(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_divide_with_overflow(this: *const Self, key: *mut Int32DivideWithOverflow) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_divide_with_overflow(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_increment(this: *const Self, key: *mut Int32Increment) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_increment(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_increment_with_overflow(this: *const Self, key: *mut Int32IncrementWithOverflow) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_increment_with_overflow(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_modulus_with_overflow(this: *const Self, key: *mut Int32ModulusWithOverflow) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_modulus_with_overflow(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_multiply(this: *const Self, key: *mut Int32Multiply) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_multiply(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_multiply_overflown_bits(this: *const Self, key: *mut Int32MultiplyOverflownBits) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_multiply_overflown_bits(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_multiply_with_overflow(this: *const Self, key: *mut Int32MultiplyWithOverflow) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_multiply_with_overflow(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_negate_with_overflow(this: *const Self, key: *mut Int32NegateWithOverflow) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_negate_with_overflow(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_shift_left(this: *const Self, key: *mut Int32ShiftLeft) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_shift_left(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_shift_right(this: *const Self, key: *mut Int32ShiftRight) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_shift_right(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_shift_right_logical(this: *const Self, key: *mut Int32ShiftRightLogical) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_shift_right_logical(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_subtract(this: *const Self, key: *mut Int32Subtract) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_subtract(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_subtract_with_overflow(this: *const Self, key: *mut Int32SubtractWithOverflow) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_subtract_with_overflow(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_to_boolean(this: *const Self, key: *mut Int32ToBoolean) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_to_boolean(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_to_number(this: *const Self, key: *mut Int32ToNumber) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_to_number(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_to_string(this: *const Self, key: *mut Int32ToString) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_to_string(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int32_to_uint8_clamped(this: *const Self, key: *mut Int32ToUint8Clamped) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int32_to_uint8_clamped(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int_ptr_constant(this: *const Self, key: *mut IntPtrConstant) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int_ptr_constant(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int_ptr_to_boolean(this: *const Self, key: *mut IntPtrToBoolean) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int_ptr_to_boolean(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_int_ptr_to_number(this: *const Self, key: *mut IntPtrToNumber) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_int_ptr_to_number(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_jump(this: *const Self, key: *mut Jump) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_jump(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_jump_loop(this: *const Self, key: *mut JumpLoop) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_jump_loop(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_context_slot(this: *const Self, key: *mut LoadContextSlot) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_context_slot(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_context_slot_no_cells(this: *const Self, key: *mut LoadContextSlotNoCells) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_context_slot_no_cells(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_data_view_byte_length(this: *const Self, key: *mut LoadDataViewByteLength) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_data_view_byte_length(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_data_view_data_pointer(this: *const Self, key: *mut LoadDataViewDataPointer) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_data_view_data_pointer(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_dictionary_field(this: *const Self, key: *mut LoadDictionaryField) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_dictionary_field(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_double_constant_typed_array_element(
        this: *const Self,
        key: *mut LoadDoubleConstantTypedArrayElement,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_double_constant_typed_array_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_double_data_view_element(this: *const Self, key: *mut LoadDoubleDataViewElement) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_double_data_view_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_double_typed_array_element(
        this: *const Self,
        key: *mut LoadDoubleTypedArrayElement,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_double_typed_array_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_enum_cache_length(this: *const Self, key: *mut LoadEnumCacheLength) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_enum_cache_length(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_fixed_array_element(this: *const Self, key: *mut LoadFixedArrayElement) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_fixed_array_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_fixed_double_array_element(
        this: *const Self,
        key: *mut LoadFixedDoubleArrayElement,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_fixed_double_array_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_float64(this: *const Self, key: *mut LoadFloat64) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_global(this: *const Self, key: *mut LoadGlobal) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_global(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_holey_fixed_double_array_element(
        this: *const Self,
        key: *mut LoadHoleyFixedDoubleArrayElement,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_holey_fixed_double_array_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_int32(this: *const Self, key: *mut LoadInt32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_int32_data_view_element(this: *const Self, key: *mut LoadInt32DataViewElement) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_int32_data_view_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_named_from_super_generic(this: *const Self, key: *mut LoadNamedFromSuperGeneric) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_named_from_super_generic(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_named_generic(this: *const Self, key: *mut LoadNamedGeneric) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_named_generic(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_signed_int_constant_typed_array_element(
        this: *const Self,
        key: *mut LoadSignedIntConstantTypedArrayElement,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_signed_int_constant_typed_array_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_signed_int_typed_array_element(
        this: *const Self,
        key: *mut LoadSignedIntTypedArrayElement,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_signed_int_typed_array_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_tagged_field(this: *const Self, key: *mut LoadTaggedField) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_tagged_field(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_tagged_field_by_field_index(
        this: *const Self,
        key: *mut LoadTaggedFieldByFieldIndex,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_tagged_field_by_field_index(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_typed_array_length(this: *const Self, key: *mut LoadTypedArrayLength) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_typed_array_length(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_uint32_data_view_element(this: *const Self, key: *mut LoadUint32DataViewElement) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_uint32_data_view_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_unsigned_int_constant_typed_array_element(
        this: *const Self,
        key: *mut LoadUnsignedIntConstantTypedArrayElement,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_unsigned_int_constant_typed_array_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_load_unsigned_int_typed_array_element(
        this: *const Self,
        key: *mut LoadUnsignedIntTypedArrayElement,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_load_unsigned_int_typed_array_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_logical_not(this: *const Self, key: *mut LogicalNot) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_logical_not(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_major_gc_for_compiler_testing(this: *const Self, key: *mut MajorGCForCompilerTesting) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_major_gc_for_compiler_testing(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_map_prototype_get(this: *const Self, key: *mut MapPrototypeGet) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_map_prototype_get(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_map_prototype_get_int32_key(this: *const Self, key: *mut MapPrototypeGetInt32Key) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_map_prototype_get_int32_key(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_maybe_grow_fast_elements(this: *const Self, key: *mut MaybeGrowFastElements) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_maybe_grow_fast_elements(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_migrate_map_if_needed(this: *const Self, key: *mut MigrateMapIfNeeded) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_migrate_map_if_needed(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_new_cons_string(this: *const Self, key: *mut NewConsString) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_new_cons_string(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_number_to_string(this: *const Self, key: *mut NumberToString) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_number_to_string(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_object_is_array(this: *const Self, key: *mut ObjectIsArray) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_object_is_array(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_phi(this: *const Self, key: *mut Phi) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_phi(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_process_wasm_argument(this: *const Self, key: *mut ProcessWasmArgument) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_process_wasm_argument(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_reduce_interrupt_budget_for_loop(
        this: *const Self,
        key: *mut ReduceInterruptBudgetForLoop,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_reduce_interrupt_budget_for_loop(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_reduce_interrupt_budget_for_return(
        this: *const Self,
        key: *mut ReduceInterruptBudgetForReturn,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_reduce_interrupt_budget_for_return(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_register_input(this: *const Self, key: *mut RegisterInput) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_register_input(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_rest_length(this: *const Self, key: *mut RestLength) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_rest_length(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_retain(this: *const Self, key: *mut Retain) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_retain(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_return(this: *const Self, key: *mut Return) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_return(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_returned_value(this: *const Self, key: *mut ReturnedValue) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_returned_value(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_root_constant(this: *const Self, key: *mut RootConstant) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_root_constant(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_set_continuation_preserved_embedder_data(
        this: *const Self,
        key: *mut SetContinuationPreservedEmbedderData,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_set_continuation_preserved_embedder_data(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_set_keyed_generic(this: *const Self, key: *mut SetKeyedGeneric) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_set_keyed_generic(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_set_named_generic(this: *const Self, key: *mut SetNamedGeneric) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_set_named_generic(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_set_pending_message(this: *const Self, key: *mut SetPendingMessage) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_set_pending_message(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_set_prototype_has(this: *const Self, key: *mut SetPrototypeHas) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_set_prototype_has(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_smi_constant(this: *const Self, key: *mut SmiConstant) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_smi_constant(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_smi_to_string(this: *const Self, key: *mut SmiToString) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_smi_to_string(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_context_slot_with_write_barrier(
        this: *const Self,
        key: *mut StoreContextSlotWithWriteBarrier,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_context_slot_with_write_barrier(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_double_constant_typed_array_element(
        this: *const Self,
        key: *mut StoreDoubleConstantTypedArrayElement,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_double_constant_typed_array_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_double_data_view_element(
        this: *const Self,
        key: *mut StoreDoubleDataViewElement,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_double_data_view_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_double_typed_array_element(
        this: *const Self,
        key: *mut StoreDoubleTypedArrayElement,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_double_typed_array_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_fixed_array_element_no_write_barrier(
        this: *const Self,
        key: *mut StoreFixedArrayElementNoWriteBarrier,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_fixed_array_element_no_write_barrier(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_fixed_array_element_with_write_barrier(
        this: *const Self,
        key: *mut StoreFixedArrayElementWithWriteBarrier,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_fixed_array_element_with_write_barrier(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_fixed_double_array_element(
        this: *const Self,
        key: *mut StoreFixedDoubleArrayElement,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_fixed_double_array_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_fixed_double_array_hole(this: *const Self, key: *mut StoreFixedDoubleArrayHole) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_fixed_double_array_hole(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_fixed_holey_double_array_element(
        this: *const Self,
        key: *mut StoreFixedHoleyDoubleArrayElement,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_fixed_holey_double_array_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_float64(this: *const Self, key: *mut StoreFloat64) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_float64_context_cell(this: *const Self, key: *mut StoreFloat64ContextCell) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_float64_context_cell(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_global(this: *const Self, key: *mut StoreGlobal) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_global(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_in_array_literal_generic(
        this: *const Self,
        key: *mut StoreInArrayLiteralGeneric,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_in_array_literal_generic(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_int32(this: *const Self, key: *mut StoreInt32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_int32_context_cell(this: *const Self, key: *mut StoreInt32ContextCell) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_int32_context_cell(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_int32_data_view_element(this: *const Self, key: *mut StoreInt32DataViewElement) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_int32_data_view_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_int_constant_typed_array_element(
        this: *const Self,
        key: *mut StoreIntConstantTypedArrayElement,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_int_constant_typed_array_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_int_typed_array_element(this: *const Self, key: *mut StoreIntTypedArrayElement) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_int_typed_array_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_map(this: *const Self, key: *mut StoreMap) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_map(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_smi_context_cell(this: *const Self, key: *mut StoreSmiContextCell) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_smi_context_cell(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_tagged_field_no_write_barrier(
        this: *const Self,
        key: *mut StoreTaggedFieldNoWriteBarrier,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_tagged_field_no_write_barrier(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_tagged_field_with_write_barrier(
        this: *const Self,
        key: *mut StoreTaggedFieldWithWriteBarrier,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_tagged_field_with_write_barrier(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_store_trusted_pointer_field_with_write_barrier(
        this: *const Self,
        key: *mut StoreTrustedPointerFieldWithWriteBarrier,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_store_trusted_pointer_field_with_write_barrier(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_string_at(this: *const Self, key: *mut StringAt) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_string_at(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_string_concat(this: *const Self, key: *mut StringConcat) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_string_concat(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_string_equal(this: *const Self, key: *mut StringEqual) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_string_equal(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_string_index_of(this: *const Self, key: *mut StringIndexOf) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_string_index_of(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_string_length(this: *const Self, key: *mut StringLength) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_string_length(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_string_locale_compare_intl(this: *const Self, key: *mut StringLocaleCompareIntl) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_string_locale_compare_intl(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_string_slice(this: *const Self, key: *mut StringSlice) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_string_slice(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_string_substring(this: *const Self, key: *mut StringSubstring) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_string_substring(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_switch(this: *const Self, key: *mut Switch) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_switch(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_tagged_count_leading_zeros(this: *const Self, key: *mut TaggedCountLeadingZeros) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_tagged_count_leading_zeros(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_tagged_equal(this: *const Self, key: *mut TaggedEqual) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_tagged_equal(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_tagged_index_constant(this: *const Self, key: *mut TaggedIndexConstant) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_tagged_index_constant(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_tagged_not_equal(this: *const Self, key: *mut TaggedNotEqual) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_tagged_not_equal(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_test_instance_of(this: *const Self, key: *mut TestInstanceOf) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_test_instance_of(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_test_type_of(this: *const Self, key: *mut TestTypeOf) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_test_type_of(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_test_undetectable(this: *const Self, key: *mut TestUndetectable) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_test_undetectable(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_throw(this: *const Self, key: *mut Throw) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_throw(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_throw_if_not_callable(this: *const Self, key: *mut ThrowIfNotCallable) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_throw_if_not_callable(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_throw_if_not_super_constructor(
        this: *const Self,
        key: *mut ThrowIfNotSuperConstructor,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_throw_if_not_super_constructor(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_throw_reference_error_if_tdz_hole(
        this: *const Self,
        key: *mut ThrowReferenceErrorIfTdzHole,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_throw_reference_error_if_tdz_hole(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_throw_super_already_called_if_not_tdz_hole(
        this: *const Self,
        key: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_throw_super_already_called_if_not_tdz_hole(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_throw_super_not_called_if_tdz_hole(
        this: *const Self,
        key: *mut ThrowSuperNotCalledIfTdzHole,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_throw_super_not_called_if_tdz_hole(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_to_boolean(this: *const Self, key: *mut ToBoolean) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_to_boolean(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_to_boolean_logical_not(this: *const Self, key: *mut ToBooleanLogicalNot) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_to_boolean_logical_not(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_to_name(this: *const Self, key: *mut ToName) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_to_name(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_to_number_or_numeric(this: *const Self, key: *mut ToNumberOrNumeric) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_to_number_or_numeric(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_to_object(this: *const Self, key: *mut ToObject) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_to_object(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_to_string(this: *const Self, key: *mut ToString) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_to_string(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_transition_and_store_array_element(
        this: *const Self,
        key: *mut TransitionAndStoreArrayElement,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_transition_and_store_array_element(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_transition_elements_kind(this: *const Self, key: *mut TransitionElementsKind) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_transition_elements_kind(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_transition_elements_kind_or_check_map(
        this: *const Self,
        key: *mut TransitionElementsKindOrCheckMap,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_transition_elements_kind_or_check_map(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_trap(this: *const Self, key: *mut Trap) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_trap(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_truncate_checked_number_as_safe_int_to_int32(
        this: *const Self,
        key: *mut TruncateCheckedNumberAsSafeIntToInt32,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_truncate_checked_number_as_safe_int_to_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_truncate_checked_number_or_oddball_to_int32(
        this: *const Self,
        key: *mut TruncateCheckedNumberOrOddballToInt32,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_truncate_checked_number_or_oddball_to_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_truncate_float64_as_safe_int_to_int32(
        this: *const Self,
        key: *mut TruncateFloat64AsSafeIntToInt32,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_truncate_float64_as_safe_int_to_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_truncate_float64_to_int32(this: *const Self, key: *mut TruncateFloat64ToInt32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_truncate_float64_to_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_truncate_holey_float64_as_safe_int_to_int32(
        this: *const Self,
        key: *mut TruncateHoleyFloat64AsSafeIntToInt32,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_truncate_holey_float64_as_safe_int_to_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_truncate_holey_float64_to_int32(
        this: *const Self,
        key: *mut TruncateHoleyFloat64ToInt32,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_truncate_holey_float64_to_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_truncate_uint32_to_int32(this: *const Self, key: *mut TruncateUint32ToInt32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_truncate_uint32_to_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_truncate_unsafe_number_as_safe_int_to_int32(
        this: *const Self,
        key: *mut TruncateUnsafeNumberAsSafeIntToInt32,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_truncate_unsafe_number_as_safe_int_to_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_truncate_unsafe_number_or_oddball_to_int32(
        this: *const Self,
        key: *mut TruncateUnsafeNumberOrOddballToInt32,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_truncate_unsafe_number_or_oddball_to_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_trusted_constant(this: *const Self, key: *mut TrustedConstant) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_trusted_constant(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_turbofan_static_assert(this: *const Self, key: *mut TurbofanStaticAssert) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_turbofan_static_assert(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_uint32_constant(this: *const Self, key: *mut Uint32Constant) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_uint32_constant(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_uint32_to_number(this: *const Self, key: *mut Uint32ToNumber) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_uint32_to_number(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_uint32_to_uint8_clamped(this: *const Self, key: *mut Uint32ToUint8Clamped) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_uint32_to_uint8_clamped(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_unsafe_float64_to_holey_float64(
        this: *const Self,
        key: *mut UnsafeFloat64ToHoleyFloat64,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_unsafe_float64_to_holey_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_unsafe_float64_to_int32(this: *const Self, key: *mut UnsafeFloat64ToInt32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_unsafe_float64_to_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_unsafe_holey_float64_to_float64(
        this: *const Self,
        key: *mut UnsafeHoleyFloat64ToFloat64,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_unsafe_holey_float64_to_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_unsafe_holey_float64_to_int32(this: *const Self, key: *mut UnsafeHoleyFloat64ToInt32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_unsafe_holey_float64_to_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_unsafe_int32_to_uint32(this: *const Self, key: *mut UnsafeInt32ToUint32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_unsafe_int32_to_uint32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_unsafe_number_or_oddball_to_float64(
        this: *const Self,
        key: *mut UnsafeNumberOrOddballToFloat64,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_unsafe_number_or_oddball_to_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_unsafe_number_or_oddball_to_holey_float64(
        this: *const Self,
        key: *mut UnsafeNumberOrOddballToHoleyFloat64,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_unsafe_number_or_oddball_to_holey_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_unsafe_number_to_float64(this: *const Self, key: *mut UnsafeNumberToFloat64) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_unsafe_number_to_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_unsafe_smi_tag_float64(this: *const Self, key: *mut UnsafeSmiTagFloat64) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_unsafe_smi_tag_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_unsafe_smi_tag_holey_float64(this: *const Self, key: *mut UnsafeSmiTagHoleyFloat64) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_unsafe_smi_tag_holey_float64(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_unsafe_smi_tag_int32(this: *const Self, key: *mut UnsafeSmiTagInt32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_unsafe_smi_tag_int32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_unsafe_smi_tag_int_ptr(this: *const Self, key: *mut UnsafeSmiTagIntPtr) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_unsafe_smi_tag_int_ptr(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_unsafe_smi_tag_uint32(this: *const Self, key: *mut UnsafeSmiTagUint32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_unsafe_smi_tag_uint32(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_unsafe_smi_untag(this: *const Self, key: *mut UnsafeSmiUntag) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_unsafe_smi_untag(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_unwrap_string_wrapper(this: *const Self, key: *mut UnwrapStringWrapper) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_unwrap_string_wrapper(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_update_js_array_length(this: *const Self, key: *mut UpdateJSArrayLength) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_update_js_array_length(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_weak_map_prototype_get(this: *const Self, key: *mut WeakMapPrototypeGet) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_weak_map_prototype_get(
            HashEqHash::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

impl HashElementStringHash {
    #[inline]
    pub unsafe fn call_str(this: *const Self, key: *const i8) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_str(StringHash { _empty: 0 }, key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_string_string_hash(this: *const Self, key: *const basic_string<i8>) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_string(StringHash { _empty: 0 }, key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_string_view_string_hash(this: *const Self, key: basic_string_view<i8, CharTraitsI8>) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_string_view(StringHash { _empty: 0 }, key, (*this).seed)
    }
}

impl HashElementI32Hash {
    #[inline]
    pub unsafe fn call_i32_i32_ref(this: *const Self, key: i32, p2: *mut i32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_i32_i32(
            Hash::<i32> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_i32_i32_hash(this: *const Self, key: i32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_i32_i32(
            Hash::<i32> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

impl HashElementU32 {
    #[inline]
    pub unsafe fn call_u32_u32_ref(this: *const Self, key: u32, p2: *mut u32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_u32(Hash::<u32> { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_u32_u32_hash(this: *const Self, key: u32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_u32(Hash::<u32> { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }
}

impl HashElementUsizeHash {
    #[inline]
    pub unsafe fn call_usize_usize_hash(this: *const Self, key: usize) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_usize(
            Hash::<usize> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

impl HashElementBasePage {
    #[inline]
    pub unsafe fn call_base_page_base_page_ptr(
        this: *const Self,
        key: *mut BasePage,
        p2: *const *mut BasePage,
        p3: *mut isize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hash::<*mut BasePage> { _empty: 0, _of: std::marker::PhantomData }.call_2::<BasePage>(key) ^ (*this).seed
    }

    #[inline]
    pub unsafe fn call_base_page_base_page_ptr_hash(this: *const Self, key: *mut BasePage) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hash::<*mut BasePage> { _empty: 0, _of: std::marker::PhantomData }.call_2::<BasePage>(key) ^ (*this).seed
    }
}

impl HashElementMutablePage {
    #[inline]
    pub unsafe fn call_mutable_page_mutable_page_ptr(
        self,
        key: *mut MutablePage,
        p2: *const *mut MutablePage,
        p3: *mut UniquePtrTypedSlots,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashBasePage { _empty: 0 }.call(key as *mut base_page::BasePage) ^ self.seed
    }

    #[inline]
    pub unsafe fn call_mutable_page_mutable_page_ptr_hash(self, key: *mut MutablePage) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashBasePage { _empty: 0 }.call(key as *mut base_page::BasePage) ^ self.seed
    }
}

impl HashElementObjectHasher {
    #[inline]
    pub unsafe fn call_heap_object_heap_object(
        self,
        key: TaggedHeapObject,
        p2: *const TaggedHeapObject,
        p3: *mut SmallVector<TaggedHeapObject, 1>,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(key.base)) ^ self.seed
    }

    #[inline]
    pub unsafe fn call_heap_object_object_hasher(self, key: TaggedHeapObject) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(key.base)) ^ self.seed
    }

    #[inline]
    pub unsafe fn call_string(self, key: Tagged<String>, p2: *mut Tagged<String>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(key.base.base)) ^ self.seed
    }

    #[inline]
    pub unsafe fn call_js_object_js_object(
        self,
        key: TaggedUnion<UnionCppHeapExternalObject>,
        p2: *mut TaggedUnion<UnionCppHeapExternalObject>,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(key.base.base)) ^ self.seed
    }

    #[inline]
    pub unsafe fn call_js_object_object_hasher(self, key: TaggedUnion<UnionCppHeapExternalObject>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(key.base.base)) ^ self.seed
    }
}

impl HashKeyMutablePage {
    #[inline]
    pub unsafe fn call_mutable_page(this: *const Self, seed: usize) -> usize {
        HashElementMutablePage::new_2(HashMutablePage { _empty: 0 }, seed)
            .call_mutable_page_mutable_page_ptr_hash((*this).key)
    }

    /// Static version of the above to pass to type erased functions.
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_mutable_page(data as *const Self, seed)
    }
}

impl HashKeyHeapObject {
    #[inline]
    pub unsafe fn call_object_hasher(this: *const Self, seed: usize) -> usize {
        HashElementObjectHasher::new_2(ObjectHasher { _empty: 0 }, seed).call_heap_object_object_hasher((*this).key)
    }

    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_object_hasher(data as *const Self, seed)
    }
}

impl HashKeyHeapObjectHeader {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyHeapObjectHeader_2 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyAstRawString {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInstruction {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyAllocateOp {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyPackNode {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBasicBlock {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyNodeBase {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyHeapObjectHeader_3 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyIsolate {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyNormalPage {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBlock {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBasicBlock_2 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyDeoptFrame {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInlinedAllocation {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadTaggedField {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyAbort {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyAllocateElementsArray {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyAllocationBlock {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyArgumentsElements {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyArgumentsLength {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyAssertInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyAssertPeeled {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyAssertRangeFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyAssertRangeInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyAssumeMap {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyAssumeType {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBigIntBinaryOperation {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBigIntCompare {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBigIntNegate {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBranchIfFloat64Compare {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBranchIfFloat64IsHole {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBranchIfFloat64IsUndefinedOrHole {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBranchIfFloat64ToBooleanTrue {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBranchIfHoleyFloat64ToBooleanTrue {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBranchIfInt32BitwiseAndNonZero {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBranchIfInt32Compare {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBranchIfInt32ToBooleanTrue {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBranchIfIntPtrToBooleanTrue {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBranchIfJSReceiver {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBranchIfReferenceEqual {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBranchIfRootConstant {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBranchIfSmi {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBranchIfToBooleanTrue {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBranchIfTypedArrayBounds {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBranchIfUint32Compare {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBranchIfUndefinedOrNull {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBranchIfUndetectable {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBuiltinStringFromCharCode {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCall {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCallBuiltin {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCallForwardVarargs {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCallKnownApiFunction {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCallKnownBuiltin {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCallKnownJSFunction {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCallRuntime {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCallSelf {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCallWithArrayLike {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCallWithSpread {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyChangeFloat64ToHoleyFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyChangeInt32ToFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyChangeInt32ToHoleyFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyChangeIntPtrToFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyChangeUint32ToFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyChangeUint32ToHoleyFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckCacheIndicesNotCleared {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckConstructResult {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckDerivedConstructResult {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckDetectableCallable {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckDynamicValue {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckFloat64IsSmi {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckFloat64SameValue {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckHeapObject {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckHoleyFloat64IsSmi {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckHoleyFloat64NotHoleOrUndefined {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckHomomorphicMap {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckInstanceType {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckInt32Condition {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckInt32IsSmi {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckIntPtrIsSmi {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckJSDataViewBounds {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckJSReceiverOrNullOrUndefined {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckMaglevType {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckMaps {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckMapsWithAlreadyLoadedMap {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckMapsWithMigration {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckMapsWithMigrationAndDeopt {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckNotHole {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckNotUndefined {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckNumber {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckSmi {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckString {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckStringOrOddball {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckStringOrStringWrapper {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckSymbol {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckTypedArrayBounds {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckTypedArrayValid {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckUint32IsSmi {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckValue {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckValueEqualsInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckValueEqualsString {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedFloat64ToInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedFloat64ToSmiSizedInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedFloat64ToUint32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedHoleyFloat64ToFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedHoleyFloat64ToInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedHoleyFloat64ToSmiSizedInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedHoleyFloat64ToUint32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedInt32ToUint32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedIntPtrToInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedIntPtrToUint32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedInternalizedString {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedNumberOrOddballToFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedNumberOrOddballToHoleyFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedNumberOrOddballToUint8Clamped {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedNumberToFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedNumberToInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedObjectToIndex {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedSmiDecrement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedSmiIncrement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedSmiSizedInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedSmiTagFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedSmiTagHoleyFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedSmiTagInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedSmiTagIntPtr {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedSmiTagUint32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedSmiUntag {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckedUint32ToInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCheckpointedJump {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyConsStringMap {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyConstantGapMove {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyConstruct {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyConstructForwardVarargs {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyConstructWithSpread {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyConvertHoleToUndefined {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyConvertReceiver {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCreateArrayLiteral {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCreateClosure {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCreateFastArrayElements {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCreateFunctionContext {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCreateObjectLiteral {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCreateRegExpLiteral {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCreateShallowArrayLiteral {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCreateShallowObjectLiteral {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyDead {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyDeadValue {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyDebugBreak {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyDefineKeyedOwnGeneric {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyDefineNamedOwnGeneric {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyDeleteProperty {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyDeopt {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyEnsureWritableFastElements {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyExtendPropertiesBackingStore {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFastCreateClosure {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64Abs {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64Add {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64Compare {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64Constant {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64CountLeadingZeros {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64Divide {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64Exponentiate {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64Ieee754Binary {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64Ieee754Unary {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64Max {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64Min {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64Modulus {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64Multiply {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64Negate {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64Round {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64RoundToFloat32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64SameValue {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64SpeculateSafeAdd {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64Sqrt {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64Subtract {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64ToBoolean {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64ToSilencedFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64ToString {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64ToTagged {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFloat64ToUint8Clamped {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyForInNext {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyForInPrepare {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFulfillPromise {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFunctionEntryStackCheck {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGapMove {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGeneratorRestoreRegister {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGeneratorStore {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericAdd {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericBitwiseAnd {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericBitwiseNot {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericBitwiseOr {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericBitwiseXor {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericDecrement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericDivide {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericEqual {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericExponentiate {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericGreaterThan {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericGreaterThanOrEqual {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericIncrement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericLessThan {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericLessThanOrEqual {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericModulus {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericMultiply {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericNegate {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericShiftLeft {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericShiftRight {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericShiftRightLogical {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericStrictEqual {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGenericSubtract {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGetContinuationPreservedEmbedderData {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGetIterator {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGetKeyedGeneric {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGetSecondReturnedValue {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyGetTemplateObject {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyHandleNoHeapWritesInterrupt {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyHasInPrototypeChain {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyHeapConstant {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyHoleyFloat64Constant {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyHoleyFloat64IsUndefinedOrHole {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyHoleyFloat64ToTagged {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyIdentity {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInitialValue {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32AbsWithOverflow {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32Add {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32AddWithOverflow {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32BitwiseAnd {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32BitwiseNot {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32BitwiseOr {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32BitwiseXor {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32Compare {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32Constant {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32CountLeadingZeros {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32Decrement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32DecrementWithOverflow {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32Divide {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32DivideWithOverflow {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32Increment {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32IncrementWithOverflow {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32ModulusWithOverflow {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32Multiply {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32MultiplyOverflownBits {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32MultiplyWithOverflow {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32NegateWithOverflow {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32ShiftLeft {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32ShiftRight {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32ShiftRightLogical {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32Subtract {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32SubtractWithOverflow {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32ToBoolean {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32ToNumber {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32ToString {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyInt32ToUint8Clamped {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyIntPtrConstant {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyIntPtrToBoolean {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyIntPtrToNumber {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyJump {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyJumpLoop {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadContextSlot {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadContextSlotNoCells {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadDataViewByteLength {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadDataViewDataPointer {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadDictionaryField {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadDoubleConstantTypedArrayElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadDoubleDataViewElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadDoubleTypedArrayElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadEnumCacheLength {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadFixedArrayElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadFixedDoubleArrayElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadGlobal {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadHoleyFixedDoubleArrayElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadInt32DataViewElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadNamedFromSuperGeneric {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadNamedGeneric {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadSignedIntConstantTypedArrayElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadSignedIntTypedArrayElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadTaggedField_2 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadTaggedFieldByFieldIndex {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadTypedArrayLength {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadUint32DataViewElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadUnsignedIntConstantTypedArrayElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLoadUnsignedIntTypedArrayElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyLogicalNot {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyMajorGCForCompilerTesting {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyMapPrototypeGet {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyMapPrototypeGetInt32Key {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyMaybeGrowFastElements {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyMigrateMapIfNeeded {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyNewConsString {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyNumberToString {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyObjectIsArray {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyProcessWasmArgument {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyReduceInterruptBudgetForLoop {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyReduceInterruptBudgetForReturn {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyRegisterInput {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyRestLength {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyRetain {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyReturn {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyReturnedValue {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyRootConstant {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeySetContinuationPreservedEmbedderData {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeySetKeyedGeneric {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeySetNamedGeneric {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeySetPendingMessage {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeySetPrototypeHas {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeySmiConstant {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeySmiToString {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreContextSlotWithWriteBarrier {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreDoubleConstantTypedArrayElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreDoubleDataViewElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreDoubleTypedArrayElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreFixedArrayElementNoWriteBarrier {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreFixedArrayElementWithWriteBarrier {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreFixedDoubleArrayElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreFixedDoubleArrayHole {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreFixedHoleyDoubleArrayElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreFloat64ContextCell {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreGlobal {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreInArrayLiteralGeneric {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreInt32ContextCell {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreInt32DataViewElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreIntConstantTypedArrayElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreIntTypedArrayElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreMap {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreSmiContextCell {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreTaggedFieldNoWriteBarrier {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreTaggedFieldWithWriteBarrier {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStoreTrustedPointerFieldWithWriteBarrier {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStringAt {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStringConcat {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStringEqual {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStringIndexOf {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStringLength {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStringLocaleCompareIntl {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStringSlice {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStringSubstring {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeySwitch {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTaggedCountLeadingZeros {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTaggedEqual {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTaggedIndexConstant {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTaggedNotEqual {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTestInstanceOf {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTestTypeOf {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTestUndetectable {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyThrow {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyThrowIfNotCallable {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyThrowIfNotSuperConstructor {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyThrowReferenceErrorIfTdzHole {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyThrowSuperAlreadyCalledIfNotTdzHole {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyThrowSuperNotCalledIfTdzHole {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyToBoolean {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyToBooleanLogicalNot {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyToName {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyToNumberOrNumeric {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyToObject {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyToString {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTransitionAndStoreArrayElement {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTransitionElementsKind {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTransitionElementsKindOrCheckMap {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTrap {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTruncateCheckedNumberAsSafeIntToInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTruncateCheckedNumberOrOddballToInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTruncateFloat64AsSafeIntToInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTruncateFloat64ToInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTruncateHoleyFloat64AsSafeIntToInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTruncateHoleyFloat64ToInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTruncateUint32ToInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTruncateUnsafeNumberAsSafeIntToInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTruncateUnsafeNumberOrOddballToInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTrustedConstant {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyTurbofanStaticAssert {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyUint32Constant {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyUint32ToNumber {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyUint32ToUint8Clamped {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyUnsafeFloat64ToHoleyFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyUnsafeFloat64ToInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyUnsafeHoleyFloat64ToFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyUnsafeHoleyFloat64ToInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyUnsafeInt32ToUint32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyUnsafeNumberOrOddballToFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyUnsafeNumberOrOddballToHoleyFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyUnsafeNumberToFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyUnsafeSmiTagFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyUnsafeSmiTagHoleyFloat64 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyUnsafeSmiTagInt32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyUnsafeSmiTagIntPtr {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyUnsafeSmiTagUint32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyUnsafeSmiUntag {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyUnwrapStringWrapper {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyUpdateJSArrayLength {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyVirtualObject {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyWeakMapPrototypeGet {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyPhi {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyPhi_2 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyValueNode {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyVirtualObject_2 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStr {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call_usize(data as *const Self, seed) }
}

impl HashKeyStringView {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call_usize(data as *const Self, seed) }
}

impl HashKeyI32I32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl HashKeyOpIndexPair {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl HashKeyU32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl HashKeyUsize {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl HashKeyWasmCodePointer {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl HashKeyBlockIndex {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl HashKeyMemoryAddress {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl HashKeyOpIndex {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl HashKeyStringV {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl HashKeyNone {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl HashKeyObjectField {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl HashKeyBasePage {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_3(data as *const Self, seed)
    }
}

impl HashKeyCppGCManagedBase {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_4(data as *const Self, seed)
    }
}

impl HashKeyCppHeapExternalObject {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_4(data as *const Self, seed)
    }
}

impl HashKeyExternalString {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_4(data as *const Self, seed)
    }
}

impl HashKeyJSObject {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_4(data as *const Self, seed)
    }
}

impl HashKeyStringTagged {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_4(data as *const Self, seed)
    }
}

impl EqualElement<*const i8, StringEq> {
    #[inline]
    pub unsafe fn call_str(
        self,
        lhs: *const basic_string<i8>,
        p2: *const basic_string<i8>,
        p3: *mut *mut HeapEntry,
    ) -> bool {
        return StringEq { _empty: 0 }
            .call(<basic_string<i8>>::to_string_view(lhs), basic_string_view::<i8, CharTraitsI8>::from_s(self.rhs));
    }
}

impl EqualElementI32I32 {
    #[inline]
    pub unsafe fn call_i32_equal_to(this: *const Self, lhs: i32, p2: *mut i32) -> bool {
        return equal_to::<i32> { _empty: 0, _of: std::marker::PhantomData }.call_5(lhs, (*this).rhs);
    }
}

impl EqualElementU32 {
    #[inline]
    pub unsafe fn call_u32_equal_to(this: *const Self, lhs: u32, p2: *mut u32) -> bool {
        return equal_to::<u32> { _empty: 0, _of: std::marker::PhantomData }.call_5(lhs, (*this).rhs);
    }
}

impl EqualElement<TaggedHeapObject, KeyEqualSafe> {
    #[inline]
    pub unsafe fn call_heap_object(
        self,
        lhs: TaggedHeapObject,
        p2: *const TaggedHeapObject,
        p3: *mut SmallVector<TaggedHeapObject, 1>,
    ) -> bool {
        return KeyEqualSafe { _empty: 0 }
            .call(TaggedObject::from_tagged_impl(lhs.base), TaggedObject::from_tagged_impl(self.rhs.base));
    }
}

impl EqualElementStringTagged {
    #[inline]
    pub unsafe fn call_key_equal_safe(self, lhs: Tagged<String>, p2: *mut Tagged<String>) -> bool {
        return KeyEqualSafe { _empty: 0 }
            .call(TaggedObject::from_tagged_impl(lhs.base.base), TaggedObject::from_tagged_impl(self.rhs.base.base));
    }
}

impl EqualElementWasmCodePointer {
    #[inline]
    pub unsafe fn call_wasm_code_pointer(
        this: *const Self,
        lhs: WasmCodePointer,
        p2: *const WasmCodePointer,
        p3: *mut u32,
    ) -> bool {
        return equal_to::<WasmCodePointer> { _empty: 0, _of: std::marker::PhantomData }
            .call_wasm_code_pointer(lhs, (*this).rhs);
    }
}

impl EqualElementBlockIndex {
    #[inline]
    pub unsafe fn call_block_index(
        this: *const Self,
        lhs: BlockIndex,
        p2: *const BlockIndex,
        p3: *mut optional_2<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>,
    ) -> bool {
        return equal_to::<BlockIndex> { _empty: 0, _of: std::marker::PhantomData }.call_block_index(lhs, (*this).rhs);
    }
}

impl EqualElementMemoryAddress {
    #[inline]
    pub unsafe fn call_memory_address(
        this: *const Self,
        lhs: MemoryAddress,
        p2: *const MemoryAddress,
        p3: *mut SnapshotTableKeyKeyDataOpIndex,
    ) -> bool {
        return equal_to::<MemoryAddress> { _empty: 0, _of: std::marker::PhantomData }
            .call_memory_address(lhs, *(*this).rhs);
    }
}

impl EqualElementStringV {
    #[inline]
    pub unsafe fn call_string(
        this: *const Self,
        lhs: V<String>,
        p2: *const V<String>,
        p3: *mut pair<ElidedStringPart, ElidedStringPart>,
    ) -> bool {
        return equal_to::<V<String>> { _empty: 0, _of: std::marker::PhantomData }.call_v(lhs, (*this).rhs);
    }
}

impl EqualElementNone {
    #[inline]
    pub unsafe fn call_none(this: *const Self, lhs: V<None_>, p2: *mut V<None_>) -> bool {
        return equal_to::<V<None_>> { _empty: 0, _of: std::marker::PhantomData }.call_v(lhs, (*this).rhs);
    }
}

impl EqualElementAbort {
    #[inline]
    pub unsafe fn call_abort(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_abort(lhs, (*this).rhs);
    }
}

impl EqualElementAllocateElementsArray {
    #[inline]
    pub unsafe fn call_allocate_elements_array(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_allocate_elements_array(lhs, (*this).rhs);
    }
}

impl EqualElementAllocationBlock {
    #[inline]
    pub unsafe fn call_allocation_block(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_allocation_block(lhs, (*this).rhs);
    }
}

impl EqualElementArgumentsElements {
    #[inline]
    pub unsafe fn call_arguments_elements(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_arguments_elements(lhs, (*this).rhs);
    }
}

impl EqualElementArgumentsLength {
    #[inline]
    pub unsafe fn call_arguments_length(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_arguments_length(lhs, (*this).rhs);
    }
}

impl EqualElementAssertEscapeAnalysisElided {
    #[inline]
    pub unsafe fn call_assert_escape_analysis_elided(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_assert_escape_analysis_elided(lhs, (*this).rhs);
    }
}

impl EqualElementAssertInt32 {
    #[inline]
    pub unsafe fn call_assert_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_assert_int32(lhs, (*this).rhs);
    }
}

impl EqualElementAssertPeeled {
    #[inline]
    pub unsafe fn call_assert_peeled(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_assert_peeled(lhs, (*this).rhs);
    }
}

impl EqualElementAssertRangeFloat64 {
    #[inline]
    pub unsafe fn call_assert_range_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_assert_range_float64(lhs, (*this).rhs);
    }
}

impl EqualElementAssertRangeInt32 {
    #[inline]
    pub unsafe fn call_assert_range_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_assert_range_int32(lhs, (*this).rhs);
    }
}

impl EqualElementAssumeMap {
    #[inline]
    pub unsafe fn call_assume_map(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_assume_map(lhs, (*this).rhs);
    }
}

impl EqualElementAssumeType {
    #[inline]
    pub unsafe fn call_assume_type(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_assume_type(lhs, (*this).rhs);
    }
}

impl EqualElementBigIntBinaryOperation {
    #[inline]
    pub unsafe fn call_bigint_binary_operation(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_bigint_binary_operation(lhs, (*this).rhs);
    }
}

impl EqualElementBigIntCompare {
    #[inline]
    pub unsafe fn call_bigint_compare(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_bigint_compare(lhs, (*this).rhs);
    }
}

impl EqualElementBigIntNegate {
    #[inline]
    pub unsafe fn call_bigint_negate(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_bigint_negate(lhs, (*this).rhs);
    }
}

impl EqualElementBranchIfFloat64Compare {
    #[inline]
    pub unsafe fn call_branch_if_float64_compare(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_branch_if_float64_compare(lhs, (*this).rhs);
    }
}

impl EqualElementBranchIfFloat64IsHole {
    #[inline]
    pub unsafe fn call_branch_if_float64_is_hole(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_branch_if_float64_is_hole(lhs, (*this).rhs);
    }
}

impl EqualElementBranchIfFloat64IsUndefinedOrHole {
    #[inline]
    pub unsafe fn call_branch_if_float64_is_undefined_or_hole(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_branch_if_float64_is_undefined_or_hole(lhs, (*this).rhs);
    }
}

impl EqualElementBranchIfFloat64ToBooleanTrue {
    #[inline]
    pub unsafe fn call_branch_if_float64_to_boolean_true(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_branch_if_float64_to_boolean_true(lhs, (*this).rhs);
    }
}

impl EqualElementBranchIfHoleyFloat64ToBooleanTrue {
    #[inline]
    pub unsafe fn call_branch_if_holey_float64_to_boolean_true(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_branch_if_holey_float64_to_boolean_true(lhs, (*this).rhs);
    }
}

impl EqualElementBranchIfInt32BitwiseAndNonZero {
    #[inline]
    pub unsafe fn call_branch_if_int32_bitwise_and_non_zero(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_branch_if_int32_bitwise_and_non_zero(lhs, (*this).rhs);
    }
}

impl EqualElementBranchIfInt32Compare {
    #[inline]
    pub unsafe fn call_branch_if_int32_compare(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_branch_if_int32_compare(lhs, (*this).rhs);
    }
}

impl EqualElementBranchIfInt32ToBooleanTrue {
    #[inline]
    pub unsafe fn call_branch_if_int32_to_boolean_true(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_branch_if_int32_to_boolean_true(lhs, (*this).rhs);
    }
}

impl EqualElementBranchIfIntPtrToBooleanTrue {
    #[inline]
    pub unsafe fn call_branch_if_int_ptr_to_boolean_true(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_branch_if_int_ptr_to_boolean_true(lhs, (*this).rhs);
    }
}

impl EqualElementBranchIfJSReceiver {
    #[inline]
    pub unsafe fn call_branch_if_js_receiver(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_branch_if_js_receiver(lhs, (*this).rhs);
    }
}

impl EqualElementBranchIfReferenceEqual {
    #[inline]
    pub unsafe fn call_branch_if_reference_equal(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_branch_if_reference_equal(lhs, (*this).rhs);
    }
}

impl EqualElementBranchIfRootConstant {
    #[inline]
    pub unsafe fn call_branch_if_root_constant(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_branch_if_root_constant(lhs, (*this).rhs);
    }
}

impl EqualElementBranchIfSmi {
    #[inline]
    pub unsafe fn call_branch_if_smi(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_branch_if_smi(lhs, (*this).rhs);
    }
}

impl EqualElementBranchIfToBooleanTrue {
    #[inline]
    pub unsafe fn call_branch_if_to_boolean_true(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_branch_if_to_boolean_true(lhs, (*this).rhs);
    }
}

impl EqualElementBranchIfTypedArrayBounds {
    #[inline]
    pub unsafe fn call_branch_if_typed_array_bounds(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_branch_if_typed_array_bounds(lhs, (*this).rhs);
    }
}

impl EqualElementBranchIfUint32Compare {
    #[inline]
    pub unsafe fn call_branch_if_uint32_compare(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_branch_if_uint32_compare(lhs, (*this).rhs);
    }
}

impl EqualElementBranchIfUndefinedOrNull {
    #[inline]
    pub unsafe fn call_branch_if_undefined_or_null(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_branch_if_undefined_or_null(lhs, (*this).rhs);
    }
}

impl EqualElementBranchIfUndetectable {
    #[inline]
    pub unsafe fn call_branch_if_undetectable(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_branch_if_undetectable(lhs, (*this).rhs);
    }
}

impl EqualElementBuiltinStringFromCharCode {
    #[inline]
    pub unsafe fn call_builtin_string_from_char_code(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_builtin_string_from_char_code(lhs, (*this).rhs);
    }
}

impl EqualElementBuiltinStringPrototypeCharCodeOrCodePointAt {
    #[inline]
    pub unsafe fn call_builtin_string_prototype_char_code_or_code_point_at(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_builtin_string_prototype_char_code_or_code_point_at(lhs, (*this).rhs);
    }
}

impl EqualElementCall {
    #[inline]
    pub unsafe fn call_call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_call(lhs, (*this).rhs);
    }
}

impl EqualElementCallBuiltin {
    #[inline]
    pub unsafe fn call_call_builtin(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_call_builtin(lhs, (*this).rhs);
    }
}

impl EqualElementCallForwardVarargs {
    #[inline]
    pub unsafe fn call_call_forward_varargs(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_call_forward_varargs(lhs, (*this).rhs);
    }
}

impl EqualElementCallKnownApiFunction {
    #[inline]
    pub unsafe fn call_call_known_api_function(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_call_known_api_function(lhs, (*this).rhs);
    }
}

impl EqualElementCallKnownBuiltin {
    #[inline]
    pub unsafe fn call_call_known_builtin(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_call_known_builtin(lhs, (*this).rhs);
    }
}

impl EqualElementCallKnownJSFunction {
    #[inline]
    pub unsafe fn call_call_known_js_function(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_call_known_js_function(lhs, (*this).rhs);
    }
}

impl EqualElementCallRuntime {
    #[inline]
    pub unsafe fn call_call_runtime(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_call_runtime(lhs, (*this).rhs);
    }
}

impl EqualElementCallSelf {
    #[inline]
    pub unsafe fn call_call_self(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_call_self(lhs, (*this).rhs);
    }
}

impl EqualElementCallWithArrayLike {
    #[inline]
    pub unsafe fn call_call_with_array_like(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_call_with_array_like(lhs, (*this).rhs);
    }
}

impl EqualElementCallWithSpread {
    #[inline]
    pub unsafe fn call_call_with_spread(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_call_with_spread(lhs, (*this).rhs);
    }
}

impl EqualElementChangeFloat64ToHoleyFloat64 {
    #[inline]
    pub unsafe fn call_change_float64_to_holey_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_change_float64_to_holey_float64(lhs, (*this).rhs);
    }
}

impl EqualElementChangeInt32ToFloat64 {
    #[inline]
    pub unsafe fn call_change_int32_to_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_change_int32_to_float64(lhs, (*this).rhs);
    }
}

impl EqualElementChangeInt32ToHoleyFloat64 {
    #[inline]
    pub unsafe fn call_change_int32_to_holey_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_change_int32_to_holey_float64(lhs, (*this).rhs);
    }
}

impl EqualElementChangeIntPtrToFloat64 {
    #[inline]
    pub unsafe fn call_change_int_ptr_to_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_change_int_ptr_to_float64(lhs, (*this).rhs);
    }
}

impl EqualElementChangeUint32ToFloat64 {
    #[inline]
    pub unsafe fn call_change_uint32_to_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_change_uint32_to_float64(lhs, (*this).rhs);
    }
}

impl EqualElementChangeUint32ToHoleyFloat64 {
    #[inline]
    pub unsafe fn call_change_uint32_to_holey_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_change_uint32_to_holey_float64(lhs, (*this).rhs);
    }
}

impl EqualElementCheckCacheIndicesNotCleared {
    #[inline]
    pub unsafe fn call_check_cache_indices_not_cleared(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_cache_indices_not_cleared(lhs, (*this).rhs);
    }
}

impl EqualElementCheckConstructResult {
    #[inline]
    pub unsafe fn call_check_construct_result(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_construct_result(lhs, (*this).rhs);
    }
}

impl EqualElementCheckDerivedConstructResult {
    #[inline]
    pub unsafe fn call_check_derived_construct_result(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_derived_construct_result(lhs, (*this).rhs);
    }
}

impl EqualElementCheckDetectableCallable {
    #[inline]
    pub unsafe fn call_check_detectable_callable(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_detectable_callable(lhs, (*this).rhs);
    }
}

impl EqualElementCheckDynamicValue {
    #[inline]
    pub unsafe fn call_check_dynamic_value(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_dynamic_value(lhs, (*this).rhs);
    }
}

impl EqualElementCheckFloat64IsSmi {
    #[inline]
    pub unsafe fn call_check_float64_is_smi(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_float64_is_smi(lhs, (*this).rhs);
    }
}

impl EqualElementCheckFloat64SameValue {
    #[inline]
    pub unsafe fn call_check_float64_same_value(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_float64_same_value(lhs, (*this).rhs);
    }
}

impl EqualElementCheckHeapObject {
    #[inline]
    pub unsafe fn call_check_heap_object(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_heap_object(lhs, (*this).rhs);
    }
}

impl EqualElementCheckHoleyFloat64IsSmi {
    #[inline]
    pub unsafe fn call_check_holey_float64_is_smi(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_holey_float64_is_smi(lhs, (*this).rhs);
    }
}

impl EqualElementCheckHoleyFloat64NotHoleOrUndefined {
    #[inline]
    pub unsafe fn call_check_holey_float64_not_hole_or_undefined(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_holey_float64_not_hole_or_undefined(lhs, (*this).rhs);
    }
}

impl EqualElementCheckHomomorphicMap {
    #[inline]
    pub unsafe fn call_check_homomorphic_map(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_homomorphic_map(lhs, (*this).rhs);
    }
}

impl EqualElementCheckInstanceType {
    #[inline]
    pub unsafe fn call_check_instance_type(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_instance_type(lhs, (*this).rhs);
    }
}

impl EqualElementCheckInt32Condition {
    #[inline]
    pub unsafe fn call_check_int32_condition(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_int32_condition(lhs, (*this).rhs);
    }
}

impl EqualElementCheckInt32IsSmi {
    #[inline]
    pub unsafe fn call_check_int32_is_smi(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_int32_is_smi(lhs, (*this).rhs);
    }
}

impl EqualElementCheckIntPtrIsSmi {
    #[inline]
    pub unsafe fn call_check_int_ptr_is_smi(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_int_ptr_is_smi(lhs, (*this).rhs);
    }
}

impl EqualElementCheckJSDataViewBounds {
    #[inline]
    pub unsafe fn call_check_js_data_view_bounds(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_js_data_view_bounds(lhs, (*this).rhs);
    }
}

impl EqualElementCheckJSReceiverOrNullOrUndefined {
    #[inline]
    pub unsafe fn call_check_js_receiver_or_null_or_undefined(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_js_receiver_or_null_or_undefined(lhs, (*this).rhs);
    }
}

impl EqualElementCheckMaglevType {
    #[inline]
    pub unsafe fn call_check_maglev_type(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_maglev_type(lhs, (*this).rhs);
    }
}

impl EqualElementCheckMaps {
    #[inline]
    pub unsafe fn call_check_maps(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_maps(lhs, (*this).rhs);
    }
}

impl EqualElementCheckMapsWithAlreadyLoadedMap {
    #[inline]
    pub unsafe fn call_check_maps_with_already_loaded_map(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_maps_with_already_loaded_map(lhs, (*this).rhs);
    }
}

impl EqualElementCheckMapsWithMigration {
    #[inline]
    pub unsafe fn call_check_maps_with_migration(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_maps_with_migration(lhs, (*this).rhs);
    }
}

impl EqualElementCheckMapsWithMigrationAndDeopt {
    #[inline]
    pub unsafe fn call_check_maps_with_migration_and_deopt(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_maps_with_migration_and_deopt(lhs, (*this).rhs);
    }
}

impl EqualElementCheckNotHole {
    #[inline]
    pub unsafe fn call_check_not_hole(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_not_hole(lhs, (*this).rhs);
    }
}

impl EqualElementCheckNotUndefined {
    #[inline]
    pub unsafe fn call_check_not_undefined(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_not_undefined(lhs, (*this).rhs);
    }
}

impl EqualElementCheckNumber {
    #[inline]
    pub unsafe fn call_check_number(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_number(lhs, (*this).rhs);
    }
}

impl EqualElementCheckSmi {
    #[inline]
    pub unsafe fn call_check_smi(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_check_smi(lhs, (*this).rhs);
    }
}

impl EqualElementCheckString {
    #[inline]
    pub unsafe fn call_check_string(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_string(lhs, (*this).rhs);
    }
}

impl EqualElementCheckStringOrOddball {
    #[inline]
    pub unsafe fn call_check_string_or_oddball(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_string_or_oddball(lhs, (*this).rhs);
    }
}

impl EqualElementCheckStringOrStringWrapper {
    #[inline]
    pub unsafe fn call_check_string_or_string_wrapper(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_string_or_string_wrapper(lhs, (*this).rhs);
    }
}

impl EqualElementCheckSymbol {
    #[inline]
    pub unsafe fn call_check_symbol(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_symbol(lhs, (*this).rhs);
    }
}

impl EqualElementCheckTypedArrayBounds {
    #[inline]
    pub unsafe fn call_check_typed_array_bounds(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_typed_array_bounds(lhs, (*this).rhs);
    }
}

impl EqualElementCheckTypedArrayValid {
    #[inline]
    pub unsafe fn call_check_typed_array_valid(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_typed_array_valid(lhs, (*this).rhs);
    }
}

impl EqualElementCheckUint32IsSmi {
    #[inline]
    pub unsafe fn call_check_uint32_is_smi(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_uint32_is_smi(lhs, (*this).rhs);
    }
}

impl EqualElementCheckValue {
    #[inline]
    pub unsafe fn call_check_value(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_value(lhs, (*this).rhs);
    }
}

impl EqualElementCheckValueEqualsInt32 {
    #[inline]
    pub unsafe fn call_check_value_equals_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_value_equals_int32(lhs, (*this).rhs);
    }
}

impl EqualElementCheckValueEqualsString {
    #[inline]
    pub unsafe fn call_check_value_equals_string(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_check_value_equals_string(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedFloat64ToInt32 {
    #[inline]
    pub unsafe fn call_checked_float64_to_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_float64_to_int32(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedFloat64ToSmiSizedInt32 {
    #[inline]
    pub unsafe fn call_checked_float64_to_smi_sized_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_float64_to_smi_sized_int32(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedFloat64ToUint32 {
    #[inline]
    pub unsafe fn call_checked_float64_to_uint32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_float64_to_uint32(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedHoleyFloat64ToFloat64 {
    #[inline]
    pub unsafe fn call_checked_holey_float64_to_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_holey_float64_to_float64(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedHoleyFloat64ToInt32 {
    #[inline]
    pub unsafe fn call_checked_holey_float64_to_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_holey_float64_to_int32(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedHoleyFloat64ToSmiSizedInt32 {
    #[inline]
    pub unsafe fn call_checked_holey_float64_to_smi_sized_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_holey_float64_to_smi_sized_int32(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedHoleyFloat64ToUint32 {
    #[inline]
    pub unsafe fn call_checked_holey_float64_to_uint32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_holey_float64_to_uint32(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedInt32ToUint32 {
    #[inline]
    pub unsafe fn call_checked_int32_to_uint32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_int32_to_uint32(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedIntPtrToInt32 {
    #[inline]
    pub unsafe fn call_checked_int_ptr_to_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_int_ptr_to_int32(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedIntPtrToUint32 {
    #[inline]
    pub unsafe fn call_checked_int_ptr_to_uint32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_int_ptr_to_uint32(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedInternalizedString {
    #[inline]
    pub unsafe fn call_checked_internalized_string(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_internalized_string(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedNumberOrOddballToFloat64 {
    #[inline]
    pub unsafe fn call_checked_number_or_oddball_to_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_number_or_oddball_to_float64(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedNumberOrOddballToHoleyFloat64 {
    #[inline]
    pub unsafe fn call_checked_number_or_oddball_to_holey_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_number_or_oddball_to_holey_float64(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedNumberOrOddballToUint8Clamped {
    #[inline]
    pub unsafe fn call_checked_number_or_oddball_to_uint8_clamped(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_number_or_oddball_to_uint8_clamped(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedNumberToFloat64 {
    #[inline]
    pub unsafe fn call_checked_number_to_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_number_to_float64(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedNumberToInt32 {
    #[inline]
    pub unsafe fn call_checked_number_to_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_number_to_int32(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedObjectToIndex {
    #[inline]
    pub unsafe fn call_checked_object_to_index(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_object_to_index(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedSmiDecrement {
    #[inline]
    pub unsafe fn call_checked_smi_decrement(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_smi_decrement(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedSmiIncrement {
    #[inline]
    pub unsafe fn call_checked_smi_increment(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_smi_increment(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedSmiSizedInt32 {
    #[inline]
    pub unsafe fn call_checked_smi_sized_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_smi_sized_int32(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedSmiTagFloat64 {
    #[inline]
    pub unsafe fn call_checked_smi_tag_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_smi_tag_float64(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedSmiTagHoleyFloat64 {
    #[inline]
    pub unsafe fn call_checked_smi_tag_holey_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_smi_tag_holey_float64(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedSmiTagInt32 {
    #[inline]
    pub unsafe fn call_checked_smi_tag_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_smi_tag_int32(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedSmiTagIntPtr {
    #[inline]
    pub unsafe fn call_checked_smi_tag_int_ptr(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_smi_tag_int_ptr(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedSmiTagUint32 {
    #[inline]
    pub unsafe fn call_checked_smi_tag_uint32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_smi_tag_uint32(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedSmiUntag {
    #[inline]
    pub unsafe fn call_checked_smi_untag(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_smi_untag(lhs, (*this).rhs);
    }
}

impl EqualElementCheckedUint32ToInt32 {
    #[inline]
    pub unsafe fn call_checked_uint32_to_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checked_uint32_to_int32(lhs, (*this).rhs);
    }
}

impl EqualElementCheckpointedJump {
    #[inline]
    pub unsafe fn call_checkpointed_jump(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_checkpointed_jump(lhs, (*this).rhs);
    }
}

impl EqualElementConsStringMap {
    #[inline]
    pub unsafe fn call_cons_string_map(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_cons_string_map(lhs, (*this).rhs);
    }
}

impl EqualElementConstantGapMove {
    #[inline]
    pub unsafe fn call_constant_gap_move(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_constant_gap_move(lhs, (*this).rhs);
    }
}

impl EqualElementConstruct {
    #[inline]
    pub unsafe fn call_construct(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_construct(lhs, (*this).rhs);
    }
}

impl EqualElementConstructForwardVarargs {
    #[inline]
    pub unsafe fn call_construct_forward_varargs(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_construct_forward_varargs(lhs, (*this).rhs);
    }
}

impl EqualElementConstructWithSpread {
    #[inline]
    pub unsafe fn call_construct_with_spread(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_construct_with_spread(lhs, (*this).rhs);
    }
}

impl EqualElementConvertHoleToUndefined {
    #[inline]
    pub unsafe fn call_convert_hole_to_undefined(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_convert_hole_to_undefined(lhs, (*this).rhs);
    }
}

impl EqualElementConvertReceiver {
    #[inline]
    pub unsafe fn call_convert_receiver(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_convert_receiver(lhs, (*this).rhs);
    }
}

impl EqualElementCreateArrayLiteral {
    #[inline]
    pub unsafe fn call_create_array_literal(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_create_array_literal(lhs, (*this).rhs);
    }
}

impl EqualElementCreateClosure {
    #[inline]
    pub unsafe fn call_create_closure(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_create_closure(lhs, (*this).rhs);
    }
}

impl EqualElementCreateFastArrayElements {
    #[inline]
    pub unsafe fn call_create_fast_array_elements(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_create_fast_array_elements(lhs, (*this).rhs);
    }
}

impl EqualElementCreateFunctionContext {
    #[inline]
    pub unsafe fn call_create_function_context(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_create_function_context(lhs, (*this).rhs);
    }
}

impl EqualElementCreateObjectLiteral {
    #[inline]
    pub unsafe fn call_create_object_literal(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_create_object_literal(lhs, (*this).rhs);
    }
}

impl EqualElementCreateRegExpLiteral {
    #[inline]
    pub unsafe fn call_create_regexp_literal(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_create_regexp_literal(lhs, (*this).rhs);
    }
}

impl EqualElementCreateShallowArrayLiteral {
    #[inline]
    pub unsafe fn call_create_shallow_array_literal(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_create_shallow_array_literal(lhs, (*this).rhs);
    }
}

impl EqualElementCreateShallowObjectLiteral {
    #[inline]
    pub unsafe fn call_create_shallow_object_literal(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_create_shallow_object_literal(lhs, (*this).rhs);
    }
}

impl EqualElementDead {
    #[inline]
    pub unsafe fn call_dead(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_dead(lhs, (*this).rhs);
    }
}

impl EqualElementDeadValue {
    #[inline]
    pub unsafe fn call_dead_value(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_dead_value(lhs, (*this).rhs);
    }
}

impl EqualElementDebugBreak {
    #[inline]
    pub unsafe fn call_debug_break(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_debug_break(lhs, (*this).rhs);
    }
}

impl EqualElementDefineKeyedOwnGeneric {
    #[inline]
    pub unsafe fn call_define_keyed_own_generic(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_define_keyed_own_generic(lhs, (*this).rhs);
    }
}

impl EqualElementDefineNamedOwnGeneric {
    #[inline]
    pub unsafe fn call_define_named_own_generic(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_define_named_own_generic(lhs, (*this).rhs);
    }
}

impl EqualElementDeleteProperty {
    #[inline]
    pub unsafe fn call_delete_property(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_delete_property(lhs, (*this).rhs);
    }
}

impl EqualElementDeopt {
    #[inline]
    pub unsafe fn call_deopt(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_deopt(lhs, (*this).rhs);
    }
}

impl EqualElementEnsureWritableFastElements {
    #[inline]
    pub unsafe fn call_ensure_writable_fast_elements(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_ensure_writable_fast_elements(lhs, (*this).rhs);
    }
}

impl EqualElementExtendPropertiesBackingStore {
    #[inline]
    pub unsafe fn call_extend_properties_backing_store(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_extend_properties_backing_store(lhs, (*this).rhs);
    }
}

impl EqualElementFastCreateClosure {
    #[inline]
    pub unsafe fn call_fast_create_closure(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_fast_create_closure(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64Abs {
    #[inline]
    pub unsafe fn call_float64_abs(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_abs(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64Add {
    #[inline]
    pub unsafe fn call_float64_add(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_add(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64Compare {
    #[inline]
    pub unsafe fn call_float64_compare(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_compare(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64Constant {
    #[inline]
    pub unsafe fn call_float64_constant(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_constant(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64CountLeadingZeros {
    #[inline]
    pub unsafe fn call_float64_count_leading_zeros(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_count_leading_zeros(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64Divide {
    #[inline]
    pub unsafe fn call_float64_divide(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_divide(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64Exponentiate {
    #[inline]
    pub unsafe fn call_float64_exponentiate(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_exponentiate(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64Ieee754Binary {
    #[inline]
    pub unsafe fn call_float64_ieee754_binary(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_ieee754_binary(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64Ieee754Unary {
    #[inline]
    pub unsafe fn call_float64_ieee754_unary(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_ieee754_unary(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64Max {
    #[inline]
    pub unsafe fn call_float64_max(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_max(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64Min {
    #[inline]
    pub unsafe fn call_float64_min(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_min(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64Modulus {
    #[inline]
    pub unsafe fn call_float64_modulus(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_modulus(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64Multiply {
    #[inline]
    pub unsafe fn call_float64_multiply(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_multiply(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64Negate {
    #[inline]
    pub unsafe fn call_float64_negate(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_negate(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64Round {
    #[inline]
    pub unsafe fn call_float64_round(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_round(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64RoundToFloat32 {
    #[inline]
    pub unsafe fn call_float64_round_to_float32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_round_to_float32(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64SameValue {
    #[inline]
    pub unsafe fn call_float64_same_value(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_same_value(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64SpeculateSafeAdd {
    #[inline]
    pub unsafe fn call_float64_speculate_safe_add(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_speculate_safe_add(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64Sqrt {
    #[inline]
    pub unsafe fn call_float64_sqrt(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_sqrt(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64Subtract {
    #[inline]
    pub unsafe fn call_float64_subtract(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_subtract(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64ToBoolean {
    #[inline]
    pub unsafe fn call_float64_to_boolean(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_to_boolean(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64ToSilencedFloat64 {
    #[inline]
    pub unsafe fn call_float64_to_silenced_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_to_silenced_float64(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64ToString {
    #[inline]
    pub unsafe fn call_float64_to_string(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_to_string(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64ToTagged {
    #[inline]
    pub unsafe fn call_float64_to_tagged(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_to_tagged(lhs, (*this).rhs);
    }
}

impl EqualElementFloat64ToUint8Clamped {
    #[inline]
    pub unsafe fn call_float64_to_uint8_clamped(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_float64_to_uint8_clamped(lhs, (*this).rhs);
    }
}

impl EqualElementForInNext {
    #[inline]
    pub unsafe fn call_for_in_next(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_for_in_next(lhs, (*this).rhs);
    }
}

impl EqualElementForInPrepare {
    #[inline]
    pub unsafe fn call_for_in_prepare(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_for_in_prepare(lhs, (*this).rhs);
    }
}

impl EqualElementFulfillPromise {
    #[inline]
    pub unsafe fn call_fulfill_promise(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_fulfill_promise(lhs, (*this).rhs);
    }
}

impl EqualElementFunctionEntryStackCheck {
    #[inline]
    pub unsafe fn call_function_entry_stack_check(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_function_entry_stack_check(lhs, (*this).rhs);
    }
}

impl EqualElementGapMove {
    #[inline]
    pub unsafe fn call_gap_move(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_gap_move(lhs, (*this).rhs);
    }
}

impl EqualElementGeneratorRestoreRegister {
    #[inline]
    pub unsafe fn call_generator_restore_register(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generator_restore_register(lhs, (*this).rhs);
    }
}

impl EqualElementGeneratorStore {
    #[inline]
    pub unsafe fn call_generator_store(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generator_store(lhs, (*this).rhs);
    }
}

impl EqualElementGenericAdd {
    #[inline]
    pub unsafe fn call_generic_add(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_add(lhs, (*this).rhs);
    }
}

impl EqualElementGenericBitwiseAnd {
    #[inline]
    pub unsafe fn call_generic_bitwise_and(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_bitwise_and(lhs, (*this).rhs);
    }
}

impl EqualElementGenericBitwiseNot {
    #[inline]
    pub unsafe fn call_generic_bitwise_not(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_bitwise_not(lhs, (*this).rhs);
    }
}

impl EqualElementGenericBitwiseOr {
    #[inline]
    pub unsafe fn call_generic_bitwise_or(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_bitwise_or(lhs, (*this).rhs);
    }
}

impl EqualElementGenericBitwiseXor {
    #[inline]
    pub unsafe fn call_generic_bitwise_xor(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_bitwise_xor(lhs, (*this).rhs);
    }
}

impl EqualElementGenericDecrement {
    #[inline]
    pub unsafe fn call_generic_decrement(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_decrement(lhs, (*this).rhs);
    }
}

impl EqualElementGenericDivide {
    #[inline]
    pub unsafe fn call_generic_divide(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_divide(lhs, (*this).rhs);
    }
}

impl EqualElementGenericEqual {
    #[inline]
    pub unsafe fn call_generic_equal(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_equal(lhs, (*this).rhs);
    }
}

impl EqualElementGenericExponentiate {
    #[inline]
    pub unsafe fn call_generic_exponentiate(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_exponentiate(lhs, (*this).rhs);
    }
}

impl EqualElementGenericGreaterThan {
    #[inline]
    pub unsafe fn call_generic_greater_than(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_greater_than(lhs, (*this).rhs);
    }
}

impl EqualElementGenericGreaterThanOrEqual {
    #[inline]
    pub unsafe fn call_generic_greater_than_or_equal(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_greater_than_or_equal(lhs, (*this).rhs);
    }
}

impl EqualElementGenericIncrement {
    #[inline]
    pub unsafe fn call_generic_increment(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_increment(lhs, (*this).rhs);
    }
}

impl EqualElementGenericLessThan {
    #[inline]
    pub unsafe fn call_generic_less_than(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_less_than(lhs, (*this).rhs);
    }
}

impl EqualElementGenericLessThanOrEqual {
    #[inline]
    pub unsafe fn call_generic_less_than_or_equal(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_less_than_or_equal(lhs, (*this).rhs);
    }
}

impl EqualElementGenericModulus {
    #[inline]
    pub unsafe fn call_generic_modulus(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_modulus(lhs, (*this).rhs);
    }
}

impl EqualElementGenericMultiply {
    #[inline]
    pub unsafe fn call_generic_multiply(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_multiply(lhs, (*this).rhs);
    }
}

impl EqualElementGenericNegate {
    #[inline]
    pub unsafe fn call_generic_negate(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_negate(lhs, (*this).rhs);
    }
}

impl EqualElementGenericShiftLeft {
    #[inline]
    pub unsafe fn call_generic_shift_left(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_shift_left(lhs, (*this).rhs);
    }
}

impl EqualElementGenericShiftRight {
    #[inline]
    pub unsafe fn call_generic_shift_right(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_shift_right(lhs, (*this).rhs);
    }
}

impl EqualElementGenericShiftRightLogical {
    #[inline]
    pub unsafe fn call_generic_shift_right_logical(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_shift_right_logical(lhs, (*this).rhs);
    }
}

impl EqualElementGenericStrictEqual {
    #[inline]
    pub unsafe fn call_generic_strict_equal(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_strict_equal(lhs, (*this).rhs);
    }
}

impl EqualElementGenericSubtract {
    #[inline]
    pub unsafe fn call_generic_subtract(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_generic_subtract(lhs, (*this).rhs);
    }
}

impl EqualElementGetContinuationPreservedEmbedderData {
    #[inline]
    pub unsafe fn call_get_continuation_preserved_embedder_data(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_get_continuation_preserved_embedder_data(lhs, (*this).rhs);
    }
}

impl EqualElementGetIterator {
    #[inline]
    pub unsafe fn call_get_iterator(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_get_iterator(lhs, (*this).rhs);
    }
}

impl EqualElementGetKeyedGeneric {
    #[inline]
    pub unsafe fn call_get_keyed_generic(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_get_keyed_generic(lhs, (*this).rhs);
    }
}

impl EqualElementGetSecondReturnedValue {
    #[inline]
    pub unsafe fn call_get_second_returned_value(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_get_second_returned_value(lhs, (*this).rhs);
    }
}

impl EqualElementGetTemplateObject {
    #[inline]
    pub unsafe fn call_get_template_object(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_get_template_object(lhs, (*this).rhs);
    }
}

impl EqualElementHandleNoHeapWritesInterrupt {
    #[inline]
    pub unsafe fn call_handle_no_heap_writes_interrupt(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_handle_no_heap_writes_interrupt(lhs, (*this).rhs);
    }
}

impl EqualElementHasInPrototypeChain {
    #[inline]
    pub unsafe fn call_has_in_prototype_chain(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_has_in_prototype_chain(lhs, (*this).rhs);
    }
}

impl EqualElementHeapConstant {
    #[inline]
    pub unsafe fn call_heap_constant(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_heap_constant(lhs, (*this).rhs);
    }
}

impl EqualElementHoleyFloat64Constant {
    #[inline]
    pub unsafe fn call_holey_float64_constant(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_holey_float64_constant(lhs, (*this).rhs);
    }
}

impl EqualElementHoleyFloat64IsUndefinedOrHole {
    #[inline]
    pub unsafe fn call_holey_float64_is_undefined_or_hole(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_holey_float64_is_undefined_or_hole(lhs, (*this).rhs);
    }
}

impl EqualElementHoleyFloat64ToTagged {
    #[inline]
    pub unsafe fn call_holey_float64_to_tagged(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_holey_float64_to_tagged(lhs, (*this).rhs);
    }
}

impl EqualElementIdentity {
    #[inline]
    pub unsafe fn call_identity(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_identity(lhs, (*this).rhs);
    }
}

impl EqualElementInitialValue {
    #[inline]
    pub unsafe fn call_initial_value(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_initial_value(lhs, (*this).rhs);
    }
}

impl EqualElementInlinedAllocation_2 {
    #[inline]
    pub unsafe fn call_inlined_allocation(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_inlined_allocation(lhs, (*this).rhs);
    }
}

impl EqualElementInt32AbsWithOverflow {
    #[inline]
    pub unsafe fn call_int32_abs_with_overflow(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_abs_with_overflow(lhs, (*this).rhs);
    }
}

impl EqualElementInt32Add {
    #[inline]
    pub unsafe fn call_int32_add(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_int32_add(lhs, (*this).rhs);
    }
}

impl EqualElementInt32AddWithOverflow {
    #[inline]
    pub unsafe fn call_int32_add_with_overflow(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_add_with_overflow(lhs, (*this).rhs);
    }
}

impl EqualElementInt32BitwiseAnd {
    #[inline]
    pub unsafe fn call_int32_bitwise_and(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_bitwise_and(lhs, (*this).rhs);
    }
}

impl EqualElementInt32BitwiseNot {
    #[inline]
    pub unsafe fn call_int32_bitwise_not(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_bitwise_not(lhs, (*this).rhs);
    }
}

impl EqualElementInt32BitwiseOr {
    #[inline]
    pub unsafe fn call_int32_bitwise_or(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_bitwise_or(lhs, (*this).rhs);
    }
}

impl EqualElementInt32BitwiseXor {
    #[inline]
    pub unsafe fn call_int32_bitwise_xor(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_bitwise_xor(lhs, (*this).rhs);
    }
}

impl EqualElementInt32Compare {
    #[inline]
    pub unsafe fn call_int32_compare(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_compare(lhs, (*this).rhs);
    }
}

impl EqualElementInt32Constant {
    #[inline]
    pub unsafe fn call_int32_constant(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_constant(lhs, (*this).rhs);
    }
}

impl EqualElementInt32CountLeadingZeros {
    #[inline]
    pub unsafe fn call_int32_count_leading_zeros(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_count_leading_zeros(lhs, (*this).rhs);
    }
}

impl EqualElementInt32Decrement {
    #[inline]
    pub unsafe fn call_int32_decrement(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_decrement(lhs, (*this).rhs);
    }
}

impl EqualElementInt32DecrementWithOverflow {
    #[inline]
    pub unsafe fn call_int32_decrement_with_overflow(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_decrement_with_overflow(lhs, (*this).rhs);
    }
}

impl EqualElementInt32Divide {
    #[inline]
    pub unsafe fn call_int32_divide(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_divide(lhs, (*this).rhs);
    }
}

impl EqualElementInt32DivideWithOverflow {
    #[inline]
    pub unsafe fn call_int32_divide_with_overflow(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_divide_with_overflow(lhs, (*this).rhs);
    }
}

impl EqualElementInt32Increment {
    #[inline]
    pub unsafe fn call_int32_increment(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_increment(lhs, (*this).rhs);
    }
}

impl EqualElementInt32IncrementWithOverflow {
    #[inline]
    pub unsafe fn call_int32_increment_with_overflow(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_increment_with_overflow(lhs, (*this).rhs);
    }
}

impl EqualElementInt32ModulusWithOverflow {
    #[inline]
    pub unsafe fn call_int32_modulus_with_overflow(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_modulus_with_overflow(lhs, (*this).rhs);
    }
}

impl EqualElementInt32Multiply {
    #[inline]
    pub unsafe fn call_int32_multiply(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_multiply(lhs, (*this).rhs);
    }
}

impl EqualElementInt32MultiplyOverflownBits {
    #[inline]
    pub unsafe fn call_int32_multiply_overflown_bits(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_multiply_overflown_bits(lhs, (*this).rhs);
    }
}

impl EqualElementInt32MultiplyWithOverflow {
    #[inline]
    pub unsafe fn call_int32_multiply_with_overflow(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_multiply_with_overflow(lhs, (*this).rhs);
    }
}

impl EqualElementInt32NegateWithOverflow {
    #[inline]
    pub unsafe fn call_int32_negate_with_overflow(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_negate_with_overflow(lhs, (*this).rhs);
    }
}

impl EqualElementInt32ShiftLeft {
    #[inline]
    pub unsafe fn call_int32_shift_left(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_shift_left(lhs, (*this).rhs);
    }
}

impl EqualElementInt32ShiftRight {
    #[inline]
    pub unsafe fn call_int32_shift_right(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_shift_right(lhs, (*this).rhs);
    }
}

impl EqualElementInt32ShiftRightLogical {
    #[inline]
    pub unsafe fn call_int32_shift_right_logical(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_shift_right_logical(lhs, (*this).rhs);
    }
}

impl EqualElementInt32Subtract {
    #[inline]
    pub unsafe fn call_int32_subtract(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_subtract(lhs, (*this).rhs);
    }
}

impl EqualElementInt32SubtractWithOverflow {
    #[inline]
    pub unsafe fn call_int32_subtract_with_overflow(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_subtract_with_overflow(lhs, (*this).rhs);
    }
}

impl EqualElementInt32ToBoolean {
    #[inline]
    pub unsafe fn call_int32_to_boolean(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_to_boolean(lhs, (*this).rhs);
    }
}

impl EqualElementInt32ToNumber {
    #[inline]
    pub unsafe fn call_int32_to_number(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_to_number(lhs, (*this).rhs);
    }
}

impl EqualElementInt32ToString {
    #[inline]
    pub unsafe fn call_int32_to_string(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_to_string(lhs, (*this).rhs);
    }
}

impl EqualElementInt32ToUint8Clamped {
    #[inline]
    pub unsafe fn call_int32_to_uint8_clamped(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int32_to_uint8_clamped(lhs, (*this).rhs);
    }
}

impl EqualElementIntPtrConstant {
    #[inline]
    pub unsafe fn call_int_ptr_constant(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int_ptr_constant(lhs, (*this).rhs);
    }
}

impl EqualElementIntPtrToBoolean {
    #[inline]
    pub unsafe fn call_int_ptr_to_boolean(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int_ptr_to_boolean(lhs, (*this).rhs);
    }
}

impl EqualElementIntPtrToNumber {
    #[inline]
    pub unsafe fn call_int_ptr_to_number(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_int_ptr_to_number(lhs, (*this).rhs);
    }
}

impl EqualElementJump {
    #[inline]
    pub unsafe fn call_jump(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_jump(lhs, (*this).rhs);
    }
}

impl EqualElementJumpLoop {
    #[inline]
    pub unsafe fn call_jump_loop(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_jump_loop(lhs, (*this).rhs);
    }
}

impl EqualElementLoadContextSlot {
    #[inline]
    pub unsafe fn call_load_context_slot(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_context_slot(lhs, (*this).rhs);
    }
}

impl EqualElementLoadContextSlotNoCells {
    #[inline]
    pub unsafe fn call_load_context_slot_no_cells(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_context_slot_no_cells(lhs, (*this).rhs);
    }
}

impl EqualElementLoadDataViewByteLength {
    #[inline]
    pub unsafe fn call_load_data_view_byte_length(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_data_view_byte_length(lhs, (*this).rhs);
    }
}

impl EqualElementLoadDataViewDataPointer {
    #[inline]
    pub unsafe fn call_load_data_view_data_pointer(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_data_view_data_pointer(lhs, (*this).rhs);
    }
}

impl EqualElementLoadDictionaryField {
    #[inline]
    pub unsafe fn call_load_dictionary_field(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_dictionary_field(lhs, (*this).rhs);
    }
}

impl EqualElementLoadDoubleConstantTypedArrayElement {
    #[inline]
    pub unsafe fn call_load_double_constant_typed_array_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_double_constant_typed_array_element(lhs, (*this).rhs);
    }
}

impl EqualElementLoadDoubleDataViewElement {
    #[inline]
    pub unsafe fn call_load_double_data_view_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_double_data_view_element(lhs, (*this).rhs);
    }
}

impl EqualElementLoadDoubleTypedArrayElement {
    #[inline]
    pub unsafe fn call_load_double_typed_array_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_double_typed_array_element(lhs, (*this).rhs);
    }
}

impl EqualElementLoadEnumCacheLength {
    #[inline]
    pub unsafe fn call_load_enum_cache_length(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_enum_cache_length(lhs, (*this).rhs);
    }
}

impl EqualElementLoadFixedArrayElement {
    #[inline]
    pub unsafe fn call_load_fixed_array_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_fixed_array_element(lhs, (*this).rhs);
    }
}

impl EqualElementLoadFixedDoubleArrayElement {
    #[inline]
    pub unsafe fn call_load_fixed_double_array_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_fixed_double_array_element(lhs, (*this).rhs);
    }
}

impl EqualElementLoadFloat64 {
    #[inline]
    pub unsafe fn call_load_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_float64(lhs, (*this).rhs);
    }
}

impl EqualElementLoadGlobal {
    #[inline]
    pub unsafe fn call_load_global(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_global(lhs, (*this).rhs);
    }
}

impl EqualElementLoadHoleyFixedDoubleArrayElement {
    #[inline]
    pub unsafe fn call_load_holey_fixed_double_array_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_holey_fixed_double_array_element(lhs, (*this).rhs);
    }
}

impl EqualElementLoadInt32 {
    #[inline]
    pub unsafe fn call_load_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_int32(lhs, (*this).rhs);
    }
}

impl EqualElementLoadInt32DataViewElement {
    #[inline]
    pub unsafe fn call_load_int32_data_view_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_int32_data_view_element(lhs, (*this).rhs);
    }
}

impl EqualElementLoadNamedFromSuperGeneric {
    #[inline]
    pub unsafe fn call_load_named_from_super_generic(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_named_from_super_generic(lhs, (*this).rhs);
    }
}

impl EqualElementLoadNamedGeneric {
    #[inline]
    pub unsafe fn call_load_named_generic(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_named_generic(lhs, (*this).rhs);
    }
}

impl EqualElementLoadSignedIntConstantTypedArrayElement {
    #[inline]
    pub unsafe fn call_load_signed_int_constant_typed_array_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_signed_int_constant_typed_array_element(lhs, (*this).rhs);
    }
}

impl EqualElementLoadSignedIntTypedArrayElement {
    #[inline]
    pub unsafe fn call_load_signed_int_typed_array_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_signed_int_typed_array_element(lhs, (*this).rhs);
    }
}

impl EqualElementLoadTaggedField_2 {
    #[inline]
    pub unsafe fn call_load_tagged_field(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_tagged_field(lhs, (*this).rhs);
    }
}

impl EqualElementLoadTaggedFieldByFieldIndex {
    #[inline]
    pub unsafe fn call_load_tagged_field_by_field_index(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_tagged_field_by_field_index(lhs, (*this).rhs);
    }
}

impl EqualElementLoadTypedArrayLength {
    #[inline]
    pub unsafe fn call_load_typed_array_length(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_typed_array_length(lhs, (*this).rhs);
    }
}

impl EqualElementLoadUint32DataViewElement {
    #[inline]
    pub unsafe fn call_load_uint32_data_view_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_uint32_data_view_element(lhs, (*this).rhs);
    }
}

impl EqualElementLoadUnsignedIntConstantTypedArrayElement {
    #[inline]
    pub unsafe fn call_load_unsigned_int_constant_typed_array_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_unsigned_int_constant_typed_array_element(lhs, (*this).rhs);
    }
}

impl EqualElementLoadUnsignedIntTypedArrayElement {
    #[inline]
    pub unsafe fn call_load_unsigned_int_typed_array_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_load_unsigned_int_typed_array_element(lhs, (*this).rhs);
    }
}

impl EqualElementLogicalNot {
    #[inline]
    pub unsafe fn call_logical_not(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_logical_not(lhs, (*this).rhs);
    }
}

impl EqualElementMajorGCForCompilerTesting {
    #[inline]
    pub unsafe fn call_major_gc_for_compiler_testing(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_major_gc_for_compiler_testing(lhs, (*this).rhs);
    }
}

impl EqualElementMapPrototypeGet {
    #[inline]
    pub unsafe fn call_map_prototype_get(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_map_prototype_get(lhs, (*this).rhs);
    }
}

impl EqualElementMapPrototypeGetInt32Key {
    #[inline]
    pub unsafe fn call_map_prototype_get_int32_key(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_map_prototype_get_int32_key(lhs, (*this).rhs);
    }
}

impl EqualElementMaybeGrowFastElements {
    #[inline]
    pub unsafe fn call_maybe_grow_fast_elements(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_maybe_grow_fast_elements(lhs, (*this).rhs);
    }
}

impl EqualElementMigrateMapIfNeeded {
    #[inline]
    pub unsafe fn call_migrate_map_if_needed(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_migrate_map_if_needed(lhs, (*this).rhs);
    }
}

impl EqualElementNewConsString {
    #[inline]
    pub unsafe fn call_new_cons_string(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_new_cons_string(lhs, (*this).rhs);
    }
}

impl EqualElementNumberToString {
    #[inline]
    pub unsafe fn call_number_to_string(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_number_to_string(lhs, (*this).rhs);
    }
}

impl EqualElementObjectField {
    #[inline]
    pub unsafe fn call_object_field(
        this: *const Self,
        lhs: ObjectField,
        p2: *const ObjectField,
        p3: *mut SnapshotTableKeyObjectField,
    ) -> bool {
        return equal_to::<ObjectField> { _empty: 0, _of: std::marker::PhantomData }
            .call_object_field(lhs, (*this).rhs);
    }
}

impl EqualElementObjectIsArray {
    #[inline]
    pub unsafe fn call_object_is_array(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_object_is_array(lhs, (*this).rhs);
    }
}

impl EqualElementPhi {
    #[inline]
    pub unsafe fn call_phi(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_phi(lhs, (*this).rhs);
    }
}

impl EqualElementProcessWasmArgument {
    #[inline]
    pub unsafe fn call_process_wasm_argument(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_process_wasm_argument(lhs, (*this).rhs);
    }
}

impl EqualElementReduceInterruptBudgetForLoop {
    #[inline]
    pub unsafe fn call_reduce_interrupt_budget_for_loop(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_reduce_interrupt_budget_for_loop(lhs, (*this).rhs);
    }
}

impl EqualElementReduceInterruptBudgetForReturn {
    #[inline]
    pub unsafe fn call_reduce_interrupt_budget_for_return(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_reduce_interrupt_budget_for_return(lhs, (*this).rhs);
    }
}

impl EqualElementRegisterInput {
    #[inline]
    pub unsafe fn call_register_input(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_register_input(lhs, (*this).rhs);
    }
}

impl EqualElementRestLength {
    #[inline]
    pub unsafe fn call_rest_length(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_rest_length(lhs, (*this).rhs);
    }
}

impl EqualElementRetain {
    #[inline]
    pub unsafe fn call_retain(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_retain(lhs, (*this).rhs);
    }
}

impl EqualElementReturn {
    #[inline]
    pub unsafe fn call_return(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_return(lhs, (*this).rhs);
    }
}

impl EqualElementReturnedValue {
    #[inline]
    pub unsafe fn call_returned_value(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_returned_value(lhs, (*this).rhs);
    }
}

impl EqualElementRootConstant {
    #[inline]
    pub unsafe fn call_root_constant(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_root_constant(lhs, (*this).rhs);
    }
}

impl EqualElementSetContinuationPreservedEmbedderData {
    #[inline]
    pub unsafe fn call_set_continuation_preserved_embedder_data(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_set_continuation_preserved_embedder_data(lhs, (*this).rhs);
    }
}

impl EqualElementSetKeyedGeneric {
    #[inline]
    pub unsafe fn call_set_keyed_generic(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_set_keyed_generic(lhs, (*this).rhs);
    }
}

impl EqualElementSetNamedGeneric {
    #[inline]
    pub unsafe fn call_set_named_generic(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_set_named_generic(lhs, (*this).rhs);
    }
}

impl EqualElementSetPendingMessage {
    #[inline]
    pub unsafe fn call_set_pending_message(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_set_pending_message(lhs, (*this).rhs);
    }
}

impl EqualElementSetPrototypeHas {
    #[inline]
    pub unsafe fn call_set_prototype_has(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_set_prototype_has(lhs, (*this).rhs);
    }
}

impl EqualElementSmiConstant {
    #[inline]
    pub unsafe fn call_smi_constant(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_smi_constant(lhs, (*this).rhs);
    }
}

impl EqualElementSmiToString {
    #[inline]
    pub unsafe fn call_smi_to_string(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_smi_to_string(lhs, (*this).rhs);
    }
}

impl EqualElementStoreContextSlotWithWriteBarrier {
    #[inline]
    pub unsafe fn call_store_context_slot_with_write_barrier(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_context_slot_with_write_barrier(lhs, (*this).rhs);
    }
}

impl EqualElementStoreDoubleConstantTypedArrayElement {
    #[inline]
    pub unsafe fn call_store_double_constant_typed_array_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_double_constant_typed_array_element(lhs, (*this).rhs);
    }
}

impl EqualElementStoreDoubleDataViewElement {
    #[inline]
    pub unsafe fn call_store_double_data_view_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_double_data_view_element(lhs, (*this).rhs);
    }
}

impl EqualElementStoreDoubleTypedArrayElement {
    #[inline]
    pub unsafe fn call_store_double_typed_array_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_double_typed_array_element(lhs, (*this).rhs);
    }
}

impl EqualElementStoreFixedArrayElementNoWriteBarrier {
    #[inline]
    pub unsafe fn call_store_fixed_array_element_no_write_barrier(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_fixed_array_element_no_write_barrier(lhs, (*this).rhs);
    }
}

impl EqualElementStoreFixedArrayElementWithWriteBarrier {
    #[inline]
    pub unsafe fn call_store_fixed_array_element_with_write_barrier(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_fixed_array_element_with_write_barrier(lhs, (*this).rhs);
    }
}

impl EqualElementStoreFixedDoubleArrayElement {
    #[inline]
    pub unsafe fn call_store_fixed_double_array_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_fixed_double_array_element(lhs, (*this).rhs);
    }
}

impl EqualElementStoreFixedDoubleArrayHole {
    #[inline]
    pub unsafe fn call_store_fixed_double_array_hole(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_fixed_double_array_hole(lhs, (*this).rhs);
    }
}

impl EqualElementStoreFixedHoleyDoubleArrayElement {
    #[inline]
    pub unsafe fn call_store_fixed_holey_double_array_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_fixed_holey_double_array_element(lhs, (*this).rhs);
    }
}

impl EqualElementStoreFloat64 {
    #[inline]
    pub unsafe fn call_store_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_float64(lhs, (*this).rhs);
    }
}

impl EqualElementStoreFloat64ContextCell {
    #[inline]
    pub unsafe fn call_store_float64_context_cell(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_float64_context_cell(lhs, (*this).rhs);
    }
}

impl EqualElementStoreGlobal {
    #[inline]
    pub unsafe fn call_store_global(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_global(lhs, (*this).rhs);
    }
}

impl EqualElementStoreInArrayLiteralGeneric {
    #[inline]
    pub unsafe fn call_store_in_array_literal_generic(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_in_array_literal_generic(lhs, (*this).rhs);
    }
}

impl EqualElementStoreInt32 {
    #[inline]
    pub unsafe fn call_store_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_int32(lhs, (*this).rhs);
    }
}

impl EqualElementStoreInt32ContextCell {
    #[inline]
    pub unsafe fn call_store_int32_context_cell(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_int32_context_cell(lhs, (*this).rhs);
    }
}

impl EqualElementStoreInt32DataViewElement {
    #[inline]
    pub unsafe fn call_store_int32_data_view_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_int32_data_view_element(lhs, (*this).rhs);
    }
}

impl EqualElementStoreIntConstantTypedArrayElement {
    #[inline]
    pub unsafe fn call_store_int_constant_typed_array_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_int_constant_typed_array_element(lhs, (*this).rhs);
    }
}

impl EqualElementStoreIntTypedArrayElement {
    #[inline]
    pub unsafe fn call_store_int_typed_array_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_int_typed_array_element(lhs, (*this).rhs);
    }
}

impl EqualElementStoreMap {
    #[inline]
    pub unsafe fn call_store_map(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_store_map(lhs, (*this).rhs);
    }
}

impl EqualElementStoreSmiContextCell {
    #[inline]
    pub unsafe fn call_store_smi_context_cell(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_smi_context_cell(lhs, (*this).rhs);
    }
}

impl EqualElementStoreTaggedFieldNoWriteBarrier {
    #[inline]
    pub unsafe fn call_store_tagged_field_no_write_barrier(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_tagged_field_no_write_barrier(lhs, (*this).rhs);
    }
}

impl EqualElementStoreTaggedFieldWithWriteBarrier {
    #[inline]
    pub unsafe fn call_store_tagged_field_with_write_barrier(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_tagged_field_with_write_barrier(lhs, (*this).rhs);
    }
}

impl EqualElementStoreTrustedPointerFieldWithWriteBarrier {
    #[inline]
    pub unsafe fn call_store_trusted_pointer_field_with_write_barrier(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_store_trusted_pointer_field_with_write_barrier(lhs, (*this).rhs);
    }
}

impl EqualElementStringAt {
    #[inline]
    pub unsafe fn call_string_at(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_string_at(lhs, (*this).rhs);
    }
}

impl EqualElementStringConcat {
    #[inline]
    pub unsafe fn call_string_concat(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_string_concat(lhs, (*this).rhs);
    }
}

impl EqualElementStringEqual {
    #[inline]
    pub unsafe fn call_string_equal(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_string_equal(lhs, (*this).rhs);
    }
}

impl EqualElementStringIndexOf {
    #[inline]
    pub unsafe fn call_string_index_of(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_string_index_of(lhs, (*this).rhs);
    }
}

impl EqualElementStringLength {
    #[inline]
    pub unsafe fn call_string_length(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_string_length(lhs, (*this).rhs);
    }
}

impl EqualElementStringLocaleCompareIntl {
    #[inline]
    pub unsafe fn call_string_locale_compare_intl(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_string_locale_compare_intl(lhs, (*this).rhs);
    }
}

impl EqualElementStringSlice {
    #[inline]
    pub unsafe fn call_string_slice(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_string_slice(lhs, (*this).rhs);
    }
}

impl EqualElementStringSubstring {
    #[inline]
    pub unsafe fn call_string_substring(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_string_substring(lhs, (*this).rhs);
    }
}

impl EqualElementSwitch {
    #[inline]
    pub unsafe fn call_switch(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_switch(lhs, (*this).rhs);
    }
}

impl EqualElementTaggedCountLeadingZeros {
    #[inline]
    pub unsafe fn call_tagged_count_leading_zeros(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_tagged_count_leading_zeros(lhs, (*this).rhs);
    }
}

impl EqualElementTaggedEqual {
    #[inline]
    pub unsafe fn call_tagged_equal(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_tagged_equal(lhs, (*this).rhs);
    }
}

impl EqualElementTaggedIndexConstant {
    #[inline]
    pub unsafe fn call_tagged_index_constant(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_tagged_index_constant(lhs, (*this).rhs);
    }
}

impl EqualElementTaggedNotEqual {
    #[inline]
    pub unsafe fn call_tagged_not_equal(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_tagged_not_equal(lhs, (*this).rhs);
    }
}

impl EqualElementTestInstanceOf {
    #[inline]
    pub unsafe fn call_test_instance_of(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_test_instance_of(lhs, (*this).rhs);
    }
}

impl EqualElementTestTypeOf {
    #[inline]
    pub unsafe fn call_test_type_of(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_test_type_of(lhs, (*this).rhs);
    }
}

impl EqualElementTestUndetectable {
    #[inline]
    pub unsafe fn call_test_undetectable(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_test_undetectable(lhs, (*this).rhs);
    }
}

impl EqualElementThrow {
    #[inline]
    pub unsafe fn call_throw(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_throw(lhs, (*this).rhs);
    }
}

impl EqualElementThrowIfNotCallable {
    #[inline]
    pub unsafe fn call_throw_if_not_callable(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_throw_if_not_callable(lhs, (*this).rhs);
    }
}

impl EqualElementThrowIfNotSuperConstructor {
    #[inline]
    pub unsafe fn call_throw_if_not_super_constructor(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_throw_if_not_super_constructor(lhs, (*this).rhs);
    }
}

impl EqualElementThrowReferenceErrorIfTdzHole {
    #[inline]
    pub unsafe fn call_throw_reference_error_if_tdz_hole(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_throw_reference_error_if_tdz_hole(lhs, (*this).rhs);
    }
}

impl EqualElementThrowSuperAlreadyCalledIfNotTdzHole {
    #[inline]
    pub unsafe fn call_throw_super_already_called_if_not_tdz_hole(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_throw_super_already_called_if_not_tdz_hole(lhs, (*this).rhs);
    }
}

impl EqualElementThrowSuperNotCalledIfTdzHole {
    #[inline]
    pub unsafe fn call_throw_super_not_called_if_tdz_hole(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_throw_super_not_called_if_tdz_hole(lhs, (*this).rhs);
    }
}

impl EqualElementToBoolean {
    #[inline]
    pub unsafe fn call_to_boolean(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_to_boolean(lhs, (*this).rhs);
    }
}

impl EqualElementToBooleanLogicalNot {
    #[inline]
    pub unsafe fn call_to_boolean_logical_not(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_to_boolean_logical_not(lhs, (*this).rhs);
    }
}

impl EqualElementToName {
    #[inline]
    pub unsafe fn call_to_name(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_to_name(lhs, (*this).rhs);
    }
}

impl EqualElementToNumberOrNumeric {
    #[inline]
    pub unsafe fn call_to_number_or_numeric(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_to_number_or_numeric(lhs, (*this).rhs);
    }
}

impl EqualElementToObject {
    #[inline]
    pub unsafe fn call_to_object(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_to_object(lhs, (*this).rhs);
    }
}

impl EqualElementToString {
    #[inline]
    pub unsafe fn call_to_string(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_to_string(lhs, (*this).rhs);
    }
}

impl EqualElementTransitionAndStoreArrayElement {
    #[inline]
    pub unsafe fn call_transition_and_store_array_element(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_transition_and_store_array_element(lhs, (*this).rhs);
    }
}

impl EqualElementTransitionElementsKind {
    #[inline]
    pub unsafe fn call_transition_elements_kind(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_transition_elements_kind(lhs, (*this).rhs);
    }
}

impl EqualElementTransitionElementsKindOrCheckMap {
    #[inline]
    pub unsafe fn call_transition_elements_kind_or_check_map(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_transition_elements_kind_or_check_map(lhs, (*this).rhs);
    }
}

impl EqualElementTrap {
    #[inline]
    pub unsafe fn call_trap(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }.call_trap(lhs, (*this).rhs);
    }
}

impl EqualElementTruncateCheckedNumberAsSafeIntToInt32 {
    #[inline]
    pub unsafe fn call_truncate_checked_number_as_safe_int_to_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_truncate_checked_number_as_safe_int_to_int32(lhs, (*this).rhs);
    }
}

impl EqualElementTruncateCheckedNumberOrOddballToInt32 {
    #[inline]
    pub unsafe fn call_truncate_checked_number_or_oddball_to_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_truncate_checked_number_or_oddball_to_int32(lhs, (*this).rhs);
    }
}

impl EqualElementTruncateFloat64AsSafeIntToInt32 {
    #[inline]
    pub unsafe fn call_truncate_float64_as_safe_int_to_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_truncate_float64_as_safe_int_to_int32(lhs, (*this).rhs);
    }
}

impl EqualElementTruncateFloat64ToInt32 {
    #[inline]
    pub unsafe fn call_truncate_float64_to_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_truncate_float64_to_int32(lhs, (*this).rhs);
    }
}

impl EqualElementTruncateHoleyFloat64AsSafeIntToInt32 {
    #[inline]
    pub unsafe fn call_truncate_holey_float64_as_safe_int_to_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_truncate_holey_float64_as_safe_int_to_int32(lhs, (*this).rhs);
    }
}

impl EqualElementTruncateHoleyFloat64ToInt32 {
    #[inline]
    pub unsafe fn call_truncate_holey_float64_to_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_truncate_holey_float64_to_int32(lhs, (*this).rhs);
    }
}

impl EqualElementTruncateUint32ToInt32 {
    #[inline]
    pub unsafe fn call_truncate_uint32_to_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_truncate_uint32_to_int32(lhs, (*this).rhs);
    }
}

impl EqualElementTruncateUnsafeNumberAsSafeIntToInt32 {
    #[inline]
    pub unsafe fn call_truncate_unsafe_number_as_safe_int_to_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_truncate_unsafe_number_as_safe_int_to_int32(lhs, (*this).rhs);
    }
}

impl EqualElementTruncateUnsafeNumberOrOddballToInt32 {
    #[inline]
    pub unsafe fn call_truncate_unsafe_number_or_oddball_to_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_truncate_unsafe_number_or_oddball_to_int32(lhs, (*this).rhs);
    }
}

impl EqualElementTrustedConstant {
    #[inline]
    pub unsafe fn call_trusted_constant(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_trusted_constant(lhs, (*this).rhs);
    }
}

impl EqualElementTurbofanStaticAssert {
    #[inline]
    pub unsafe fn call_turbofan_static_assert(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_turbofan_static_assert(lhs, (*this).rhs);
    }
}

impl EqualElementUint32Constant {
    #[inline]
    pub unsafe fn call_uint32_constant(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_uint32_constant(lhs, (*this).rhs);
    }
}

impl EqualElementUint32ToNumber {
    #[inline]
    pub unsafe fn call_uint32_to_number(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_uint32_to_number(lhs, (*this).rhs);
    }
}

impl EqualElementUint32ToUint8Clamped {
    #[inline]
    pub unsafe fn call_uint32_to_uint8_clamped(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_uint32_to_uint8_clamped(lhs, (*this).rhs);
    }
}

impl EqualElementUnsafeFloat64ToHoleyFloat64 {
    #[inline]
    pub unsafe fn call_unsafe_float64_to_holey_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_unsafe_float64_to_holey_float64(lhs, (*this).rhs);
    }
}

impl EqualElementUnsafeFloat64ToInt32 {
    #[inline]
    pub unsafe fn call_unsafe_float64_to_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_unsafe_float64_to_int32(lhs, (*this).rhs);
    }
}

impl EqualElementUnsafeHoleyFloat64ToFloat64 {
    #[inline]
    pub unsafe fn call_unsafe_holey_float64_to_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_unsafe_holey_float64_to_float64(lhs, (*this).rhs);
    }
}

impl EqualElementUnsafeHoleyFloat64ToInt32 {
    #[inline]
    pub unsafe fn call_unsafe_holey_float64_to_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_unsafe_holey_float64_to_int32(lhs, (*this).rhs);
    }
}

impl EqualElementUnsafeInt32ToUint32 {
    #[inline]
    pub unsafe fn call_unsafe_int32_to_uint32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_unsafe_int32_to_uint32(lhs, (*this).rhs);
    }
}

impl EqualElementUnsafeNumberOrOddballToFloat64 {
    #[inline]
    pub unsafe fn call_unsafe_number_or_oddball_to_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_unsafe_number_or_oddball_to_float64(lhs, (*this).rhs);
    }
}

impl EqualElementUnsafeNumberOrOddballToHoleyFloat64 {
    #[inline]
    pub unsafe fn call_unsafe_number_or_oddball_to_holey_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_unsafe_number_or_oddball_to_holey_float64(lhs, (*this).rhs);
    }
}

impl EqualElementUnsafeNumberToFloat64 {
    #[inline]
    pub unsafe fn call_unsafe_number_to_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_unsafe_number_to_float64(lhs, (*this).rhs);
    }
}

impl EqualElementUnsafeSmiTagFloat64 {
    #[inline]
    pub unsafe fn call_unsafe_smi_tag_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_unsafe_smi_tag_float64(lhs, (*this).rhs);
    }
}

impl EqualElementUnsafeSmiTagHoleyFloat64 {
    #[inline]
    pub unsafe fn call_unsafe_smi_tag_holey_float64(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_unsafe_smi_tag_holey_float64(lhs, (*this).rhs);
    }
}

impl EqualElementUnsafeSmiTagInt32 {
    #[inline]
    pub unsafe fn call_unsafe_smi_tag_int32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_unsafe_smi_tag_int32(lhs, (*this).rhs);
    }
}

impl EqualElementUnsafeSmiTagIntPtr {
    #[inline]
    pub unsafe fn call_unsafe_smi_tag_int_ptr(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_unsafe_smi_tag_int_ptr(lhs, (*this).rhs);
    }
}

impl EqualElementUnsafeSmiTagUint32 {
    #[inline]
    pub unsafe fn call_unsafe_smi_tag_uint32(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_unsafe_smi_tag_uint32(lhs, (*this).rhs);
    }
}

impl EqualElementUnsafeSmiUntag {
    #[inline]
    pub unsafe fn call_unsafe_smi_untag(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_unsafe_smi_untag(lhs, (*this).rhs);
    }
}

impl EqualElementUnwrapStringWrapper {
    #[inline]
    pub unsafe fn call_unwrap_string_wrapper(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_unwrap_string_wrapper(lhs, (*this).rhs);
    }
}

impl EqualElementUpdateJSArrayLength {
    #[inline]
    pub unsafe fn call_update_js_array_length(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_update_js_array_length(lhs, (*this).rhs);
    }
}

impl EqualElementWeakMapPrototypeGet {
    #[inline]
    pub unsafe fn call_weak_map_prototype_get(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        return HashEqEq::<*mut NodeBase> { _empty: 0, _of: std::marker::PhantomData }
            .call_weak_map_prototype_get(lhs, (*this).rhs);
    }
}

/// Type erased function to apply `Fn` to data inside of the `slot`.
/// The data is expected to have type `T`.
pub unsafe fn type_erased_apply_to_slot_fn_heap_object_header(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*const HeapObjectHeader>;
    HashElementHashEqHash::call_ptr(&HashElementHashEqHash::new(*f, seed), *(slot as *const *const HeapObjectHeader))
}

pub unsafe fn type_erased_apply_to_slot_fn_ast_raw_string(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*const AstRawString>;
    HashElementHashEqHash_4::call_ptr(&HashElementHashEqHash_4::new(*f, seed), *(slot as *const *const AstRawString))
}

pub unsafe fn type_erased_apply_to_slot_fn_instruction(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*const Instruction>;
    HashElementHashEqHash_5::call_ptr(&HashElementHashEqHash_5::new(*f, seed), *(slot as *const *const Instruction))
}

pub unsafe fn type_erased_apply_to_slot_fn_allocate_op(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*const AllocateOp>;
    HashElementHashEqHash_6::call_ptr(&HashElementHashEqHash_6::new(*f, seed), *(slot as *const *const AllocateOp))
}

pub unsafe fn type_erased_apply_to_slot_fn_pack_node(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*const PackNode>;
    HashElementHashEqHash_7::call_ptr(&HashElementHashEqHash_7::new(*f, seed), *(slot as *const *const PackNode))
}

pub unsafe fn type_erased_apply_to_slot_fn_basic_block(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*const BasicBlock>;
    HashElementHashEqHash_8::call_ptr(&HashElementHashEqHash_8::new(*f, seed), *(slot as *const *const BasicBlock))
}

pub unsafe fn type_erased_apply_to_slot_fn_node_base(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*const NodeBase>;
    HashElementHashEqHash_9::call_ptr(&HashElementHashEqHash_9::new(*f, seed), *(slot as *const *const NodeBase))
}

pub unsafe fn type_erased_apply_to_slot_fn_heap_object_header_2(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut HeapObjectHeader>;
    HashElementHashEqHash_10::call_ptr_2::<HeapObjectHeader>(
        &HashElementHashEqHash_10::new(*f, seed),
        *(slot as *const *mut HeapObjectHeader),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_isolate(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut Isolate>;
    HashElementHashEqHash_15::call_ptr_2::<Isolate>(
        &HashElementHashEqHash_15::new(*f, seed),
        *(slot as *const *mut Isolate),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_normal_page(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut NormalPage>;
    HashElementHashEqHash_16::call_ptr_2::<NormalPage>(
        &HashElementHashEqHash_16::new(*f, seed),
        *(slot as *const *mut NormalPage),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_block(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const HashEqHash<*mut Block>;
    HashElementHashEqHash_17::call_ptr_2::<Block>(
        &HashElementHashEqHash_17::new(*f, seed),
        *(slot as *const *mut Block),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_basic_block_2(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut BasicBlock>;
    HashElementHashEqHash_18::call_ptr_2::<BasicBlock>(
        &HashElementHashEqHash_18::new(*f, seed),
        *(slot as *const *mut BasicBlock),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_deopt_frame(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut DeoptFrame>;
    HashElementHashEqHash_19::call_ptr_2::<DeoptFrame>(
        &HashElementHashEqHash_19::new(*f, seed),
        *(slot as *const *mut DeoptFrame),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_inlined_allocation(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut InlinedAllocation>;
    HashElementHashEqHash_20::call_ptr_2::<InlinedAllocation>(
        &HashElementHashEqHash_20::new(*f, seed),
        *(slot as *const *mut InlinedAllocation),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_load_tagged_field(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut LoadTaggedField>;
    HashElementHashEqHash_21::call_ptr_2::<LoadTaggedField>(
        &HashElementHashEqHash_21::new(*f, seed),
        *(slot as *const *mut LoadTaggedField),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_node_base_2(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut NodeBase>;
    HashElementHashEqHash_22::call_ptr_2::<NodeBase>(
        &HashElementHashEqHash_22::new(*f, seed),
        *(slot as *const *mut NodeBase),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_phi(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const HashEqHash<*mut Phi>;
    HashElementHashEqHash_23::call_ptr_2::<Phi>(&HashElementHashEqHash_23::new(*f, seed), *(slot as *const *mut Phi))
}

pub unsafe fn type_erased_apply_to_slot_fn_value_node(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut ValueNode>;
    HashElementHashEqHash_24::call_ptr_2::<ValueNode>(
        &HashElementHashEqHash_24::new(*f, seed),
        *(slot as *const *mut ValueNode),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_virtual_object(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut VirtualObject>;
    HashElementHashEqHash_25::call_ptr_2::<VirtualObject>(
        &HashElementHashEqHash_25::new(*f, seed),
        *(slot as *const *mut VirtualObject),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_string(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const StringHash;
    HashElementStringHash::call_string_string_hash(
        &HashElementStringHash::new(*f, seed),
        slot as *const basic_string<i8>,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_i32(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash<i32>;
    HashElementI32Hash::call_i32_i32_hash(&HashElementI32Hash::new(*f, seed), *(slot as *const i32))
}

pub unsafe fn type_erased_apply_to_slot_fn_op_index_pair(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashOpIndex;
    HashElementOpIndexPairHash::call::<pair<OpIndex, i32>>(
        &HashElementOpIndexPairHash::new(*f, seed),
        *(slot as *const pair<OpIndex, i32>),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_u32(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash<u32>;
    HashElementU32::call_u32_u32_hash(&HashElementU32::new(*f, seed), *(slot as *const u32))
}

pub unsafe fn type_erased_apply_to_slot_fn_usize(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash<usize>;
    HashElementUsizeHash::call_usize_usize_hash(&HashElementUsizeHash::new(*f, seed), *(slot as *const usize))
}

pub unsafe fn type_erased_apply_to_slot_fn_wasm_code_pointer(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<WasmCodePointer>;
    HashElementWasmCodePointer::call_5::<WasmCodePointer>(
        &HashElementWasmCodePointer::new(*f, seed),
        *(slot as *const WasmCodePointer),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_block_index(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<BlockIndex>;
    HashElementBlockIndex::call_6(&HashElementBlockIndex::new(*f, seed), *(slot as *const BlockIndex))
}

pub unsafe fn type_erased_apply_to_slot_fn_memory_address(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<MemoryAddress>;
    HashElementMemoryAddress::call_5::<*const MemoryAddress>(
        &HashElementMemoryAddress::new(*f, seed),
        slot as *const MemoryAddress,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_op_index(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<OpIndex>;
    HashElementOpIndexHash::call_6(&HashElementOpIndexHash::new(*f, seed), *(slot as *const OpIndex))
}

pub unsafe fn type_erased_apply_to_slot_fn_string_v(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<V<String>>;
    HashElementString_2::call::<V<String>>(&HashElementString_2::new(*f, seed), *(slot as *const V<String>))
}

pub unsafe fn type_erased_apply_to_slot_fn_none(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash<V<None_>>;
    HashElementNone::call::<V<None_>>(&HashElementNone::new(*f, seed), *(slot as *const V<None_>))
}

pub unsafe fn type_erased_apply_to_slot_fn_object_field(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<ObjectField>;
    HashElementObjectField::call_6(&HashElementObjectField::new(*f, seed), *(slot as *const ObjectField))
}

pub unsafe fn type_erased_apply_to_slot_fn_base_page(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const hash<*mut BasePage>;
    HashElementBasePage::call_base_page_base_page_ptr_hash(
        &HashElementBasePage::new_2(*f, seed),
        *(slot as *const *mut BasePage),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_mutable_page(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashMutablePage;
    HashElementMutablePage::new_2(*f, seed).call_mutable_page_mutable_page_ptr_hash(*(slot as *const *mut MutablePage))
}

pub unsafe fn type_erased_apply_to_slot_fn_heap_object(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const ObjectHasher;
    HashElementObjectHasher::new_2(*f, seed).call_heap_object_object_hasher(*(slot as *const TaggedHeapObject))
}

pub unsafe fn type_erased_apply_to_slot_fn_string_tagged(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const ObjectHasher;
    HashElementObjectHasher::new_2(*f, seed).call_tagged::<String>(*(slot as *const Tagged<String>))
}

pub unsafe fn type_erased_apply_to_slot_fn_js_object(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const ObjectHasher;
    HashElementObjectHasher::new_2(*f, seed)
        .call_js_object_object_hasher(*(slot as *const TaggedUnion<UnionCppHeapExternalObject>))
}
