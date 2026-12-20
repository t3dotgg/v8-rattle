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
use crate::lib::memory::{AllocatorU32, allocator, allocator_traits, default_delete, unique_ptr};
use crate::lib::new::launder;
use crate::lib::optional::OptionalVariable;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{tuple_0, tuple_1_2};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{PairMutablePage, PairRawHashSetIteratorBool_8, pair, piecewise_construct_t};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::hashing::hash;
use crate::src::base::small_vector::SmallVector;
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MemoryAddress;
use crate::src::compiler::turboshaft::operations::AllocateOp;
use crate::src::compiler::turboshaft::snapshot_table::{Key, SnapshotTableKeyOpIndex, SnapshotTableSnapshot};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::ElidedStringPart;
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::InsertSlot;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base_page;
use crate::src::heap::base_page::HashBasePage;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::mutable_page::{HashMutablePage, MutablePage};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::slot_set::TypedSlots;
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
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
use crate::src::objects::objects::{KeyEqualSafe, ObjectHasher};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::union::UnionCppGCManagedBase;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement, EqualElementNone, EqualElementString_2, HashElement, HashElementNone, HashElementOpIndex,
    HashElementString_2, HashKey, HashKeyAbort, HashKeyAllocateElementsArray, HashKeyAllocateOp,
    HashKeyAllocationBlock, HashKeyArgumentsElements, HashKeyArgumentsLength, HashKeyAssertInt32, HashKeyAssertPeeled,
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
    HashKeyHasInPrototypeChain, HashKeyHeapConstant, HashKeyHeapObjectHeader, HashKeyHeapObjectHeader_2,
    HashKeyHeapObjectHeader_3, HashKeyHoleyFloat64Constant, HashKeyHoleyFloat64IsUndefinedOrHole,
    HashKeyHoleyFloat64ToTagged, HashKeyI32I32, HashKeyIdentity, HashKeyInitialValue, HashKeyInlinedAllocation,
    HashKeyInstruction, HashKeyInt32AbsWithOverflow, HashKeyInt32Add, HashKeyInt32AddWithOverflow,
    HashKeyInt32BitwiseAnd, HashKeyInt32BitwiseNot, HashKeyInt32BitwiseOr, HashKeyInt32BitwiseXor, HashKeyInt32Compare,
    HashKeyInt32Constant, HashKeyInt32CountLeadingZeros, HashKeyInt32Decrement, HashKeyInt32DecrementWithOverflow,
    HashKeyInt32Divide, HashKeyInt32DivideWithOverflow, HashKeyInt32Increment, HashKeyInt32IncrementWithOverflow,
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
    HashKeyTruncateUnsafeNumberOrOddballToInt32, HashKeyTrustedConstant, HashKeyTurbofanStaticAssert, HashKeyU32,
    HashKeyUint32Constant, HashKeyUint32ToNumber, HashKeyUint32ToUint8Clamped, HashKeyUnsafeFloat64ToHoleyFloat64,
    HashKeyUnsafeFloat64ToInt32, HashKeyUnsafeHoleyFloat64ToFloat64, HashKeyUnsafeHoleyFloat64ToInt32,
    HashKeyUnsafeInt32ToUint32, HashKeyUnsafeNumberOrOddballToFloat64, HashKeyUnsafeNumberOrOddballToHoleyFloat64,
    HashKeyUnsafeNumberToFloat64, HashKeyUnsafeSmiTagFloat64, HashKeyUnsafeSmiTagHoleyFloat64,
    HashKeyUnsafeSmiTagInt32, HashKeyUnsafeSmiTagIntPtr, HashKeyUnsafeSmiTagUint32, HashKeyUnsafeSmiUntag,
    HashKeyUnwrapStringWrapper, HashKeyUpdateJSArrayLength, HashKeyUsize, HashKeyValueNode, HashKeyVirtualObject,
    HashKeyVirtualObject_2, HashKeyWasmCodePointer, HashKeyWeakMapPrototypeGet, is_destruction_trivial,
    map_slot_policy, map_slot_type, pair_const_first,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    EmplaceDecomposable, RawHashSetIteratorValueNodeFlatHashSetPolicy, RawHashSetValueNodeValueNodeFlatHashSetPolicy,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashWithSeed};

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct AlignedType4 {
    /// When alignment is sufficient for the allocated memory to store pointers,
    /// include a pointer member so that swisstable backing arrays end up in the
    /// pointer-containing partition for heap partitioning.
    pub pointer: i8,
}

/// A helper function for implementing apply() in map policies.
pub unsafe fn decompose_pair_str(f: EqualElement<*const i8, StringEq>, p: *mut pair<string, *mut HeapEntry>) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    f.call(pair_const_first::<string, *mut HeapEntry>(p), &raw const (*p).first, &raw mut (*p).second)
}

pub unsafe fn decompose_pair_heap_object(
    f: EqualElement<TaggedHeapObject, KeyEqualSafe>,
    p: *mut pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    f.call(
        *pair_const_first::<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn decompose_pair_mutable_page(f: HashElement<HashMutablePage, false, 8>, p: *mut PairMutablePage) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    f.call(
        *pair_const_first::<*mut MutablePage, unique_ptr<TypedSlots, default_delete<TypedSlots>>>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn decompose_pair_object_hasher(
    f: HashElement<ObjectHasher, false, 8>,
    p: *mut pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    f.call_no_is_absl(
        *pair_const_first::<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

/// A helper function for implementing apply() in set policies.
pub unsafe fn decompose_value_string(f: EqualElement<Tagged<String>, KeyEqualSafe>, arg: *mut Tagged<String>) -> bool {
    let key = arg as *const Tagged<String>;
    f.call_key_equal_safe(*key, arg)
}

pub unsafe fn decompose_value_i32(f: *mut HashElement<Hash<i32>, true, 0>, arg: *mut i32) -> usize {
    let key = arg as *const i32;
    HashElement::<Hash<i32>, true, 0>::call_0_i32(f, *key, arg)
}

pub unsafe fn decompose_value_u32(f: *mut HashElement<Hash<u32>, true, 0>, arg: *mut u32) -> usize {
    let key = arg as *const u32;
    HashElement::<Hash<u32>, true, 0>::call_0_u32(f, *key, arg)
}

pub unsafe fn decompose_value_object_hasher_string(
    f: HashElement<ObjectHasher, false, 8>,
    arg: *mut Tagged<String>,
) -> usize {
    let key = arg as *const Tagged<String>;
    f.call_8_string(*key, arg)
}

pub unsafe fn decompose_value_object_hasher_js_object(
    f: HashElement<ObjectHasher, false, 8>,
    arg: *mut TaggedUnion<UnionCppGCManagedBase>,
) -> usize {
    let key = arg as *const TaggedUnion<UnionCppGCManagedBase>;
    f.call_8_js_object(*key, arg)
}

pub unsafe fn decompose_value_insert_slot(f: *mut InsertSlot, arg: *mut i32) -> PairRawHashSetIteratorBool_8 {
    let key = arg as *const i32;
    InsertSlot::call(f, key, arg)
}

pub unsafe fn decompose_value_emplace_decomposable(
    f: *mut EmplaceDecomposable<RawHashSetValueNodeValueNodeFlatHashSetPolicy>,
    arg: *const *mut Phi,
) -> pair<RawHashSetIteratorValueNodeFlatHashSetPolicy, bool> {
    let key = arg;
    EmplaceDecomposable::<RawHashSetValueNodeValueNodeFlatHashSetPolicy>::call_hash_eq_eq(f, key, arg)
}

/// Whether pair<const K, V> and pair<K, V> are layout-compatible. If they are,
/// then it is safe to store them in a union and read from either.
pub const IS_LAYOUT_COMPATIBLE_VALUE: bool = true;

impl map_slot_policy<u32, SmallVector<u8, 8>> {
    #[inline]
    pub unsafe fn element_mut(slot: *mut map_slot_type<u32, SmallVector<u8, 8>>) -> *mut pair<u32, SmallVector<u8, 8>> {
        &raw mut (*slot).value
    }

    #[inline]
    pub unsafe fn element(slot: *const map_slot_type<u32, SmallVector<u8, 8>>) -> *const pair<u32, SmallVector<u8, 8>> {
        &raw const (*slot).value
    }

    #[inline]
    pub unsafe fn key(slot: *const map_slot_type<u32, SmallVector<u8, 8>>) -> *const u32 {
        if IS_LAYOUT_COMPATIBLE_VALUE { (*slot).key() } else { &raw const (*slot).value.first }
    }

    #[inline]
    pub unsafe fn construct_ptr_u32(
        alloc_: *mut AllocatorU32,
        slot: *mut map_slot_type<u32, SmallVector<u8, 8>>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1_2<*mut u32>,
        args_3: *mut tuple_0,
    ) {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<AllocatorU32>::construct_u32_pair(
                *alloc_,
                (*slot).mutable_value(),
                *args,
                *args_2,
                *args_3,
            );
        } else {
            allocator_traits::<AllocatorU32>::construct_u32_pair(
                *alloc_,
                &raw mut (*slot).value,
                *args,
                *args_2,
                *args_3,
            );
        }
    }

    /// Construct this slot by moving from another slot.
    #[inline]
    pub unsafe fn construct(
        alloc_: *mut AllocatorU32,
        slot: *mut map_slot_type<u32, SmallVector<u8, 8>>,
        other: *mut map_slot_type<u32, SmallVector<u8, 8>>,
    ) {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<AllocatorU32>::construct_ref_5::<
                AllocatorU32,
                pair<u32, SmallVector<u8, 8>>,
                *mut pair<u32, SmallVector<u8, 8>>,
                0,
            >(*alloc_, (*slot).mutable_value(), (*other).mutable_value());
        } else {
            allocator_traits::<AllocatorU32>::construct_ref_5::<
                AllocatorU32,
                pair<u32, SmallVector<u8, 8>>,
                *mut pair<u32, SmallVector<u8, 8>>,
                0,
            >(*alloc_, &raw mut (*slot).value, &raw mut (*other).value);
        }
    }
}

impl map_slot_policy<*const AllocateOp, *const AllocateOp> {
    #[inline]
    pub unsafe fn construct_ptr(
        alloc_: *mut ZoneAllocator<pair<*const AllocateOp, *const AllocateOp>>,
        slot: *mut map_slot_type<*const AllocateOp, *const AllocateOp>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1_2<*mut *const AllocateOp>,
        args_3: *mut tuple_0,
    ) {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<*const AllocateOp, *const AllocateOp>>>::construct(
                alloc_,
                (*slot).mutable_value(),
                *args,
                *args_2,
                *args_3,
            );
        } else {
            allocator_traits::<ZoneAllocator<pair<*const AllocateOp, *const AllocateOp>>>::construct(
                alloc_,
                &raw mut (*slot).value,
                *args,
                *args_2,
                *args_3,
            );
        }
    }
}

impl map_slot_policy<*const AllocateOp, u32> {
    #[inline]
    pub unsafe fn construct_ptr(
        alloc_: *mut ZoneAllocator<pair<*const AllocateOp, u32>>,
        slot: *mut map_slot_type<*const AllocateOp, u32>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1_2<*mut *const AllocateOp>,
        args_3: *mut tuple_0,
    ) {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<*const AllocateOp, u32>>>::construct_ref_tuple::<
                *mut ZoneAllocator<pair<*const AllocateOp, u32>>,
                *const AllocateOp,
            >(alloc_, (*slot).mutable_value(), *args, *args_2, *args_3);
        } else {
            allocator_traits::<ZoneAllocator<pair<*const AllocateOp, u32>>>::construct_ref_tuple::<
                *mut ZoneAllocator<pair<*const AllocateOp, u32>>,
                *const AllocateOp,
            >(alloc_, &raw mut (*slot).value, *args, *args_2, *args_3);
        }
    }
}

impl map_slot_policy<*mut InlinedAllocation, CandidateStatus> {
    #[inline]
    pub unsafe fn construct_ptr(
        alloc_: *mut ZoneAllocator<pair<*mut InlinedAllocation, CandidateStatus>>,
        slot: *mut map_slot_type<*mut InlinedAllocation, CandidateStatus>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1_2<*mut *mut InlinedAllocation>,
        args_3: *mut tuple_0,
    ) {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<*mut InlinedAllocation, CandidateStatus>>>::construct(
                alloc_,
                (*slot).mutable_value(),
                *args,
                *args_2,
                *args_3,
            );
        } else {
            allocator_traits::<ZoneAllocator<pair<*mut InlinedAllocation, CandidateStatus>>>::construct(
                alloc_,
                &raw mut (*slot).value,
                *args,
                *args_2,
                *args_3,
            );
        }
    }
}

impl map_slot_policy<*mut ValueNode, *mut ValueNode> {
    #[inline]
    pub unsafe fn construct_ptr_value_node(
        alloc_: *mut ZoneAllocator<pair<*mut ValueNode, *mut ValueNode>>,
        slot: *mut map_slot_type<*mut ValueNode, *mut ValueNode>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1_2<*mut *mut Phi>,
        args_3: *mut tuple_0,
    ) {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<*mut ValueNode, *mut ValueNode>>>::construct(
                alloc_,
                (*slot).mutable_value(),
                *args,
                *args_2,
                *args_3,
            );
        } else {
            allocator_traits::<ZoneAllocator<pair<*mut ValueNode, *mut ValueNode>>>::construct(
                alloc_,
                &raw mut (*slot).value,
                *args,
                *args_2,
                *args_3,
            );
        }
    }
}

impl map_slot_policy<BlockIndex, OptionalVariable> {
    #[inline]
    pub unsafe fn destroy_block_index(
        alloc_: *mut ZoneAllocator<pair<BlockIndex, OptionalVariable>>,
        slot: *mut map_slot_type<BlockIndex, OptionalVariable>,
    ) -> false_type {
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<BlockIndex, OptionalVariable>>>::destroy(
                alloc_,
                (*slot).mutable_value(),
            );
        } else {
            allocator_traits::<ZoneAllocator<pair<BlockIndex, OptionalVariable>>>::destroy(
                alloc_,
                &raw mut (*slot).value,
            );
        }
        is_destruction_trivial()
    }

    #[inline]
    pub unsafe fn transfer_block_index(
        alloc_: *mut ZoneAllocator<pair<BlockIndex, OptionalVariable>>,
        new_slot: *mut map_slot_type<BlockIndex, OptionalVariable>,
        old_slot: *mut map_slot_type<BlockIndex, OptionalVariable>,
    ) -> false_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: false_type = rt::zeroed!(false_type);
        Self::emplace(new_slot);
        if is_relocatable.to_bool::<false>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder::<*mut pair<BlockIndex, OptionalVariable>>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<BlockIndex, OptionalVariable>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<BlockIndex, OptionalVariable>>>::construct_ref_5::<
                *mut ZoneAllocator<pair<BlockIndex, OptionalVariable>>,
                pair<BlockIndex, OptionalVariable>,
                *mut pair<BlockIndex, OptionalVariable>,
                0,
            >(alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<ZoneAllocator<pair<BlockIndex, OptionalVariable>>>::construct_ref_5::<
                *mut ZoneAllocator<pair<BlockIndex, OptionalVariable>>,
                pair<BlockIndex, OptionalVariable>,
                *mut pair<BlockIndex, OptionalVariable>,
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
        alloc_: *mut allocator<pair<u32, RegallocLoopInfo>>,
        new_slot: *mut map_slot_type<u32, RegallocLoopInfo>,
        old_slot: *mut map_slot_type<u32, RegallocLoopInfo>,
    ) -> false_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: false_type = rt::zeroed!(false_type);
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
            allocator_traits::<allocator<pair<u32, RegallocLoopInfo>>>::construct_ref_5::<
                allocator<pair<u32, RegallocLoopInfo>>,
                pair<u32, RegallocLoopInfo>,
                *mut pair<u32, RegallocLoopInfo>,
                0,
            >(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<allocator<pair<u32, RegallocLoopInfo>>>::construct_ref_5::<
                allocator<pair<u32, RegallocLoopInfo>>,
                pair<u32, RegallocLoopInfo>,
                *mut pair<u32, RegallocLoopInfo>,
                0,
            >(*alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        is_relocatable
    }
}

impl HashElement<HashEqHash<*mut Isolate>, true, 0> {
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

impl HashElement<HashEqHash<*mut NodeBase>, true, 0> {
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

impl HashElement<StringHash, true, 0> {
    #[inline]
    pub unsafe fn call_str(this: *const Self, key: *const i8) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_str(StringHash { _empty: 0 }, key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_string(this: *const Self, key: *const string) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_string(StringHash { _empty: 0 }, key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_string_view(this: *const Self, key: string_view) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_string_view(StringHash { _empty: 0 }, key, (*this).seed)
    }
}

impl HashElement<Hash<i32>, true, 0> {
    #[inline]
    pub unsafe fn call_0_i32(this: *const Self, key: i32, p2: *mut i32) -> usize {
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
    pub unsafe fn call_i32_hash(this: *const Self, key: i32) -> usize {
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

impl HashElement<Hash<u32>, true, 0> {
    #[inline]
    pub unsafe fn call_0_u32(this: *const Self, key: u32, p2: *mut u32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_u32(Hash::<u32> { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_u32_u32(this: *const Self, key: u32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_u32(Hash::<u32> { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }
}

impl HashElement<Hash<usize>, true, 0> {
    #[inline]
    pub unsafe fn call_usize_hash(this: *const Self, key: usize) -> usize {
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

impl HashElement<hash<*mut BasePage>, false, 8> {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *mut BasePage, p2: *const *mut BasePage, p3: *mut isize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hash::<*mut BasePage> { _empty: 0, _of: std::marker::PhantomData }.call_3::<BasePage>(key) ^ (*this).seed
    }

    #[inline]
    pub unsafe fn call_base_page(this: *const Self, key: *mut BasePage) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hash::<*mut BasePage> { _empty: 0, _of: std::marker::PhantomData }.call_3::<BasePage>(key) ^ (*this).seed
    }
}

impl HashElement<HashMutablePage, false, 8> {
    #[inline]
    pub unsafe fn call(
        self,
        key: *mut MutablePage,
        p2: *const *mut MutablePage,
        p3: *mut unique_ptr<TypedSlots, default_delete<TypedSlots>>,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashBasePage { _empty: 0 }.call(key as *mut base_page::BasePage) ^ self.seed
    }

    #[inline]
    pub unsafe fn call_mutable_page(self, key: *mut MutablePage) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashBasePage { _empty: 0 }.call(key as *mut base_page::BasePage) ^ self.seed
    }
}

impl HashElement<ObjectHasher, false, 8> {
    #[inline]
    pub unsafe fn call_no_is_absl(
        self,
        key: TaggedHeapObject,
        p2: *const TaggedHeapObject,
        p3: *mut SmallVector<TaggedHeapObject, 1>,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(key.base)) ^ self.seed
    }

    #[inline]
    pub unsafe fn call_heap_object(self, key: TaggedHeapObject) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(key.base)) ^ self.seed
    }

    #[inline]
    pub unsafe fn call_8_string(self, key: Tagged<String>, p2: *mut Tagged<String>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(key.base.base)) ^ self.seed
    }

    #[inline]
    pub unsafe fn call_8_js_object(
        self,
        key: TaggedUnion<UnionCppGCManagedBase>,
        p2: *mut TaggedUnion<UnionCppGCManagedBase>,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(key.base.base)) ^ self.seed
    }

    #[inline]
    pub unsafe fn call_js_object(self, key: TaggedUnion<UnionCppGCManagedBase>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(key.base.base)) ^ self.seed
    }
}

impl HashKey<HashMutablePage, *mut MutablePage, false, 8> {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashElement::<HashMutablePage, false, 8>::new(HashMutablePage { _empty: 0 }, seed)
            .call_mutable_page((*this).key)
    }

    /// Static version of the above to pass to type erased functions.
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKey<ObjectHasher, TaggedHeapObject, false, 8> {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashElement::<ObjectHasher, false, 8>::new(ObjectHasher { _empty: 0 }, seed).call_heap_object((*this).key)
    }

    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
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

impl HashKey<StringHash, *const i8, true, 0> {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKey<StringHash, string_view, true, 0> {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyI32I32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyOpIndexPair {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyU32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyUsize {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyWasmCodePointer {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBlockIndex {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyMemoryAddress {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyOpIndex {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStringV {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyNone {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyObjectField {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBasePage {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCppGCManagedBase {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyCppHeapExternalObject {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyExternalString {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyJSObject {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStringTagged {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl EqualElement<*const i8, StringEq> {
    #[inline]
    pub unsafe fn call(self, lhs: *const string, p2: *const string, p3: *mut *mut HeapEntry) -> bool {
        return StringEq { _empty: 0 }.call(string::to_string_view(lhs), string_view::from_s(self.rhs));
    }
}

impl EqualElement<i32, equal_to<i32>> {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, lhs: i32, p2: *mut i32) -> bool {
        return equal_to::<i32> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, (*this).rhs);
    }
}

impl EqualElement<u32, equal_to<u32>> {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, lhs: u32, p2: *mut u32) -> bool {
        return equal_to::<u32> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, (*this).rhs);
    }
}

impl EqualElement<TaggedHeapObject, KeyEqualSafe> {
    #[inline]
    pub unsafe fn call(
        self,
        lhs: TaggedHeapObject,
        p2: *const TaggedHeapObject,
        p3: *mut SmallVector<TaggedHeapObject, 1>,
    ) -> bool {
        return KeyEqualSafe { _empty: 0 }
            .call(TaggedObject::from_tagged_impl(lhs.base), TaggedObject::from_tagged_impl(self.rhs.base));
    }
}

impl EqualElement<Tagged<String>, KeyEqualSafe> {
    #[inline]
    pub unsafe fn call_key_equal_safe(self, lhs: Tagged<String>, p2: *mut Tagged<String>) -> bool {
        return KeyEqualSafe { _empty: 0 }
            .call(TaggedObject::from_tagged_impl(lhs.base.base), TaggedObject::from_tagged_impl(self.rhs.base.base));
    }
}

impl EqualElement<WasmCodePointer, equal_to<WasmCodePointer>> {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: WasmCodePointer, p2: *const WasmCodePointer, p3: *mut u32) -> bool {
        return equal_to::<WasmCodePointer> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, (*this).rhs);
    }
}

impl EqualElement<BlockIndex, equal_to<BlockIndex>> {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: BlockIndex, p2: *const BlockIndex, p3: *mut OptionalVariable) -> bool {
        return equal_to::<BlockIndex> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, (*this).rhs);
    }
}

impl EqualElement<MemoryAddress, equal_to<MemoryAddress>, *const MemoryAddress> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        lhs: MemoryAddress,
        p2: *const MemoryAddress,
        p3: *mut SnapshotTableKeyOpIndex,
    ) -> bool {
        return equal_to::<MemoryAddress> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, *(*this).rhs);
    }
}

impl EqualElementString_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        lhs: V<String>,
        p2: *const V<String>,
        p3: *mut pair<ElidedStringPart, ElidedStringPart>,
    ) -> bool {
        return equal_to::<V<String>> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, (*this).rhs);
    }
}

impl EqualElementNone {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: V<None_>, p2: *mut V<None_>) -> bool {
        return equal_to::<V<None_>> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, (*this).rhs);
    }
}

impl EqualElement<*mut Abort, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut AllocateElementsArray, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut AllocationBlock, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ArgumentsElements, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ArgumentsLength, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut AssertEscapeAnalysisElided, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut AssertInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut AssertPeeled, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut AssertRangeFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut AssertRangeInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut AssumeMap, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut AssumeType, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BigIntBinaryOperation, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BigIntCompare, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BigIntNegate, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BranchIfFloat64Compare, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BranchIfFloat64IsHole, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BranchIfFloat64IsUndefinedOrHole, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BranchIfFloat64ToBooleanTrue, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BranchIfHoleyFloat64ToBooleanTrue, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BranchIfInt32BitwiseAndNonZero, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BranchIfInt32Compare, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BranchIfInt32ToBooleanTrue, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BranchIfIntPtrToBooleanTrue, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BranchIfJSReceiver, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BranchIfReferenceEqual, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BranchIfRootConstant, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BranchIfSmi, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BranchIfToBooleanTrue, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BranchIfTypedArrayBounds, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BranchIfUint32Compare, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BranchIfUndefinedOrNull, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BranchIfUndetectable, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BuiltinStringFromCharCode, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut BuiltinStringPrototypeCharCodeOrCodePointAt, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Call, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CallBuiltin, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CallForwardVarargs, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CallKnownApiFunction, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CallKnownBuiltin, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CallKnownJSFunction, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CallRuntime, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CallSelf, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CallWithArrayLike, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CallWithSpread, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ChangeFloat64ToHoleyFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ChangeInt32ToFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ChangeInt32ToHoleyFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ChangeIntPtrToFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ChangeUint32ToFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ChangeUint32ToHoleyFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckCacheIndicesNotCleared, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckConstructResult, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckDerivedConstructResult, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckDetectableCallable, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckDynamicValue, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckFloat64IsSmi, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckFloat64SameValue, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckHeapObject, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckHoleyFloat64IsSmi, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckHoleyFloat64NotHoleOrUndefined, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckHomomorphicMap, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckInstanceType, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckInt32Condition, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckInt32IsSmi, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckIntPtrIsSmi, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckJSDataViewBounds, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckJSReceiverOrNullOrUndefined, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckMaglevType, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckMaps, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckMapsWithAlreadyLoadedMap, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckMapsWithMigration, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckMapsWithMigrationAndDeopt, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckNotHole, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckNotUndefined, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckNumber, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckSmi, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckString, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckStringOrOddball, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckStringOrStringWrapper, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckSymbol, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckTypedArrayBounds, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckTypedArrayValid, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckUint32IsSmi, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckValue, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckValueEqualsInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckValueEqualsString, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedFloat64ToInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedFloat64ToSmiSizedInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedFloat64ToUint32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedHoleyFloat64ToFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedHoleyFloat64ToInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedHoleyFloat64ToSmiSizedInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedHoleyFloat64ToUint32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedInt32ToUint32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedIntPtrToInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedIntPtrToUint32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedInternalizedString, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedNumberOrOddballToFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedNumberOrOddballToHoleyFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedNumberOrOddballToUint8Clamped, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedNumberToFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedNumberToInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedObjectToIndex, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedSmiDecrement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedSmiIncrement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedSmiSizedInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedSmiTagFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedSmiTagHoleyFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedSmiTagInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedSmiTagIntPtr, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedSmiTagUint32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedSmiUntag, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckedUint32ToInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CheckpointedJump, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ConsStringMap, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ConstantGapMove, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Construct, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ConstructForwardVarargs, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ConstructWithSpread, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ConvertHoleToUndefined, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ConvertReceiver, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CreateArrayLiteral, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CreateClosure, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CreateFastArrayElements, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CreateFunctionContext, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CreateObjectLiteral, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CreateRegExpLiteral, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CreateShallowArrayLiteral, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut CreateShallowObjectLiteral, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Dead, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut DeadValue, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut DebugBreak, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut DefineKeyedOwnGeneric, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut DefineNamedOwnGeneric, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut DeleteProperty, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Deopt, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut EnsureWritableFastElements, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ExtendPropertiesBackingStore, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut FastCreateClosure, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64Abs, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64Add, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64Compare, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64Constant, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64CountLeadingZeros, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64Divide, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64Exponentiate, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64Ieee754Binary, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64Ieee754Unary, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64Max, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64Min, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64Modulus, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64Multiply, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64Negate, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64Round, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64RoundToFloat32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64SameValue, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64SpeculateSafeAdd, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64Sqrt, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64Subtract, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64ToBoolean, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64ToSilencedFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64ToString, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64ToTagged, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Float64ToUint8Clamped, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ForInNext, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ForInPrepare, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut FulfillPromise, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut FunctionEntryStackCheck, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GapMove, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GeneratorRestoreRegister, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GeneratorStore, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericAdd, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericBitwiseAnd, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericBitwiseNot, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericBitwiseOr, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericBitwiseXor, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericDecrement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericDivide, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericEqual, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericExponentiate, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericGreaterThan, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericGreaterThanOrEqual, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericIncrement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericLessThan, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericLessThanOrEqual, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericModulus, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericMultiply, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericNegate, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericShiftLeft, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericShiftRight, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericShiftRightLogical, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericStrictEqual, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GenericSubtract, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GetContinuationPreservedEmbedderData, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GetIterator, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GetKeyedGeneric, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GetSecondReturnedValue, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut GetTemplateObject, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut HandleNoHeapWritesInterrupt, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut HasInPrototypeChain, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut HeapConstant, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut HoleyFloat64Constant, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut HoleyFloat64IsUndefinedOrHole, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut HoleyFloat64ToTagged, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Identity, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut InitialValue, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut InlinedAllocation, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32AbsWithOverflow, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32Add, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32AddWithOverflow, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32BitwiseAnd, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32BitwiseNot, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32BitwiseOr, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32BitwiseXor, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32Compare, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32Constant, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32CountLeadingZeros, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32Decrement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32DecrementWithOverflow, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32Divide, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32DivideWithOverflow, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32Increment, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32IncrementWithOverflow, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32ModulusWithOverflow, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32Multiply, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32MultiplyOverflownBits, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32MultiplyWithOverflow, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32NegateWithOverflow, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32ShiftLeft, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32ShiftRight, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32ShiftRightLogical, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32Subtract, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32SubtractWithOverflow, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32ToBoolean, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32ToNumber, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32ToString, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Int32ToUint8Clamped, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut IntPtrConstant, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut IntPtrToBoolean, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut IntPtrToNumber, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Jump, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut JumpLoop, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadContextSlot, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadContextSlotNoCells, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadDataViewByteLength, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadDataViewDataPointer, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadDictionaryField, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadDoubleConstantTypedArrayElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadDoubleDataViewElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadDoubleTypedArrayElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadEnumCacheLength, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadFixedArrayElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadFixedDoubleArrayElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadGlobal, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadHoleyFixedDoubleArrayElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadInt32DataViewElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadNamedFromSuperGeneric, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadNamedGeneric, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadSignedIntConstantTypedArrayElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadSignedIntTypedArrayElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadTaggedField, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadTaggedFieldByFieldIndex, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadTypedArrayLength, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadUint32DataViewElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadUnsignedIntConstantTypedArrayElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LoadUnsignedIntTypedArrayElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut LogicalNot, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut MajorGCForCompilerTesting, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut MapPrototypeGet, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut MapPrototypeGetInt32Key, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut MaybeGrowFastElements, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut MigrateMapIfNeeded, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut NewConsString, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut NumberToString, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<ObjectField, equal_to<ObjectField>> {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: ObjectField, p2: *const ObjectField, p3: *mut Key) -> bool {
        return equal_to::<ObjectField> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, (*this).rhs);
    }
}

impl EqualElement<*mut ObjectIsArray, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Phi, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ProcessWasmArgument, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ReduceInterruptBudgetForLoop, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ReduceInterruptBudgetForReturn, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut RegisterInput, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut RestLength, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Retain, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Return, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ReturnedValue, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut RootConstant, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut SetContinuationPreservedEmbedderData, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut SetKeyedGeneric, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut SetNamedGeneric, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut SetPendingMessage, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut SetPrototypeHas, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut SmiConstant, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut SmiToString, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreContextSlotWithWriteBarrier, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreDoubleConstantTypedArrayElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreDoubleDataViewElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreDoubleTypedArrayElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreFixedArrayElementNoWriteBarrier, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreFixedArrayElementWithWriteBarrier, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreFixedDoubleArrayElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreFixedDoubleArrayHole, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreFixedHoleyDoubleArrayElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreFloat64ContextCell, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreGlobal, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreInArrayLiteralGeneric, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreInt32ContextCell, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreInt32DataViewElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreIntConstantTypedArrayElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreIntTypedArrayElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreMap, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreSmiContextCell, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreTaggedFieldNoWriteBarrier, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreTaggedFieldWithWriteBarrier, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StoreTrustedPointerFieldWithWriteBarrier, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StringAt, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StringConcat, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StringEqual, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StringIndexOf, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StringLength, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StringLocaleCompareIntl, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StringSlice, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut StringSubstring, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Switch, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TaggedCountLeadingZeros, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TaggedEqual, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TaggedIndexConstant, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TaggedNotEqual, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TestInstanceOf, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TestTypeOf, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TestUndetectable, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Throw, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ThrowIfNotCallable, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ThrowIfNotSuperConstructor, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ThrowReferenceErrorIfTdzHole, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ThrowSuperAlreadyCalledIfNotTdzHole, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ThrowSuperNotCalledIfTdzHole, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ToBoolean, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ToBooleanLogicalNot, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ToName, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ToNumberOrNumeric, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ToObject, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut ToString, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TransitionAndStoreArrayElement, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TransitionElementsKind, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TransitionElementsKindOrCheckMap, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Trap, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TruncateCheckedNumberAsSafeIntToInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TruncateCheckedNumberOrOddballToInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TruncateFloat64AsSafeIntToInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TruncateFloat64ToInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TruncateHoleyFloat64AsSafeIntToInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TruncateHoleyFloat64ToInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TruncateUint32ToInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TruncateUnsafeNumberAsSafeIntToInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TruncateUnsafeNumberOrOddballToInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TrustedConstant, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut TurbofanStaticAssert, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Uint32Constant, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Uint32ToNumber, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut Uint32ToUint8Clamped, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut UnsafeFloat64ToHoleyFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut UnsafeFloat64ToInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut UnsafeHoleyFloat64ToFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut UnsafeHoleyFloat64ToInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut UnsafeInt32ToUint32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut UnsafeNumberOrOddballToFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut UnsafeNumberOrOddballToHoleyFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut UnsafeNumberToFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut UnsafeSmiTagFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut UnsafeSmiTagHoleyFloat64, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut UnsafeSmiTagInt32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut UnsafeSmiTagIntPtr, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut UnsafeSmiTagUint32, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut UnsafeSmiUntag, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut UnwrapStringWrapper, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut UpdateJSArrayLength, HashEqEq<*mut NodeBase>> {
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

impl EqualElement<*mut WeakMapPrototypeGet, HashEqEq<*mut NodeBase>> {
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
    HashElement::<HashEqHash<*const HeapObjectHeader>, true, 0>::call_ptr(
        &HashElement::<HashEqHash<*const HeapObjectHeader>, true, 0>::new(*f, seed),
        *(slot as *const *const HeapObjectHeader),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_ast_raw_string(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*const AstRawString>;
    HashElement::<HashEqHash<*const AstRawString>, true, 0>::call_ptr(
        &HashElement::<HashEqHash<*const AstRawString>, true, 0>::new(*f, seed),
        *(slot as *const *const AstRawString),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_instruction(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*const Instruction>;
    HashElement::<HashEqHash<*const Instruction>, true, 0>::call_ptr(
        &HashElement::<HashEqHash<*const Instruction>, true, 0>::new(*f, seed),
        *(slot as *const *const Instruction),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_allocate_op(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*const AllocateOp>;
    HashElement::<HashEqHash<*const AllocateOp>, true, 0>::call_ptr(
        &HashElement::<HashEqHash<*const AllocateOp>, true, 0>::new(*f, seed),
        *(slot as *const *const AllocateOp),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_pack_node(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*const PackNode>;
    HashElement::<HashEqHash<*const PackNode>, true, 0>::call_ptr(
        &HashElement::<HashEqHash<*const PackNode>, true, 0>::new(*f, seed),
        *(slot as *const *const PackNode),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_basic_block(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*const BasicBlock>;
    HashElement::<HashEqHash<*const BasicBlock>, true, 0>::call_ptr(
        &HashElement::<HashEqHash<*const BasicBlock>, true, 0>::new(*f, seed),
        *(slot as *const *const BasicBlock),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_node_base(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*const NodeBase>;
    HashElement::<HashEqHash<*const NodeBase>, true, 0>::call_ptr(
        &HashElement::<HashEqHash<*const NodeBase>, true, 0>::new(*f, seed),
        *(slot as *const *const NodeBase),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_heap_object_header_2(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut HeapObjectHeader>;
    HashElement::<HashEqHash<*mut HeapObjectHeader>, true, 0>::call::<HeapObjectHeader>(
        &HashElement::<HashEqHash<*mut HeapObjectHeader>, true, 0>::new(*f, seed),
        *(slot as *const *mut HeapObjectHeader),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_isolate(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut Isolate>;
    HashElement::<HashEqHash<*mut Isolate>, true, 0>::call::<Isolate>(
        &HashElement::<HashEqHash<*mut Isolate>, true, 0>::new(*f, seed),
        *(slot as *const *mut Isolate),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_normal_page(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut NormalPage>;
    HashElement::<HashEqHash<*mut NormalPage>, true, 0>::call::<NormalPage>(
        &HashElement::<HashEqHash<*mut NormalPage>, true, 0>::new(*f, seed),
        *(slot as *const *mut NormalPage),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_block(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const HashEqHash<*mut Block>;
    HashElement::<HashEqHash<*mut Block>, true, 0>::call::<Block>(
        &HashElement::<HashEqHash<*mut Block>, true, 0>::new(*f, seed),
        *(slot as *const *mut Block),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_basic_block_2(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut BasicBlock>;
    HashElement::<HashEqHash<*mut BasicBlock>, true, 0>::call::<BasicBlock>(
        &HashElement::<HashEqHash<*mut BasicBlock>, true, 0>::new(*f, seed),
        *(slot as *const *mut BasicBlock),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_deopt_frame(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut DeoptFrame>;
    HashElement::<HashEqHash<*mut DeoptFrame>, true, 0>::call::<DeoptFrame>(
        &HashElement::<HashEqHash<*mut DeoptFrame>, true, 0>::new(*f, seed),
        *(slot as *const *mut DeoptFrame),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_inlined_allocation(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut InlinedAllocation>;
    HashElement::<HashEqHash<*mut InlinedAllocation>, true, 0>::call::<InlinedAllocation>(
        &HashElement::<HashEqHash<*mut InlinedAllocation>, true, 0>::new(*f, seed),
        *(slot as *const *mut InlinedAllocation),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_load_tagged_field(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut LoadTaggedField>;
    HashElement::<HashEqHash<*mut LoadTaggedField>, true, 0>::call::<LoadTaggedField>(
        &HashElement::<HashEqHash<*mut LoadTaggedField>, true, 0>::new(*f, seed),
        *(slot as *const *mut LoadTaggedField),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_node_base_2(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut NodeBase>;
    HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call::<NodeBase>(
        &HashElement::<HashEqHash<*mut NodeBase>, true, 0>::new(*f, seed),
        *(slot as *const *mut NodeBase),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_phi(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const HashEqHash<*mut Phi>;
    HashElement::<HashEqHash<*mut Phi>, true, 0>::call::<Phi>(
        &HashElement::<HashEqHash<*mut Phi>, true, 0>::new(*f, seed),
        *(slot as *const *mut Phi),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_value_node(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut ValueNode>;
    HashElement::<HashEqHash<*mut ValueNode>, true, 0>::call::<ValueNode>(
        &HashElement::<HashEqHash<*mut ValueNode>, true, 0>::new(*f, seed),
        *(slot as *const *mut ValueNode),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_virtual_object(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut VirtualObject>;
    HashElement::<HashEqHash<*mut VirtualObject>, true, 0>::call::<VirtualObject>(
        &HashElement::<HashEqHash<*mut VirtualObject>, true, 0>::new(*f, seed),
        *(slot as *const *mut VirtualObject),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_string(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const StringHash;
    HashElement::<StringHash, true, 0>::call_string(
        &HashElement::<StringHash, true, 0>::new(*f, seed),
        slot as *const string,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_i32(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash<i32>;
    HashElement::<Hash<i32>, true, 0>::call_i32_hash(
        &HashElement::<Hash<i32>, true, 0>::new(*f, seed),
        *(slot as *const i32),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_op_index_pair(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<pair<OpIndex, i32>>;
    HashElementOpIndex::call::<pair<OpIndex, i32>>(
        &HashElementOpIndex::new(*f, seed),
        *(slot as *const pair<OpIndex, i32>),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_u32(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash<u32>;
    HashElement::<Hash<u32>, true, 0>::call_u32_u32(
        &HashElement::<Hash<u32>, true, 0>::new(*f, seed),
        *(slot as *const u32),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_usize(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash<usize>;
    HashElement::<Hash<usize>, true, 0>::call_usize_hash(
        &HashElement::<Hash<usize>, true, 0>::new(*f, seed),
        *(slot as *const usize),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_wasm_code_pointer(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<WasmCodePointer>;
    HashElement::<Hash<WasmCodePointer>, true, 0>::call_3::<WasmCodePointer>(
        &HashElement::<Hash<WasmCodePointer>, true, 0>::new(*f, seed),
        *(slot as *const WasmCodePointer),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_block_index(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<BlockIndex>;
    HashElement::<Hash<BlockIndex>, true, 0>::call_2(
        &HashElement::<Hash<BlockIndex>, true, 0>::new(*f, seed),
        *(slot as *const BlockIndex),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_memory_address(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<MemoryAddress>;
    HashElement::<Hash<MemoryAddress>, true, 0>::call_3::<*const MemoryAddress>(
        &HashElement::<Hash<MemoryAddress>, true, 0>::new(*f, seed),
        slot as *const MemoryAddress,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_op_index(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<OpIndex>;
    HashElement::<Hash<OpIndex>, true, 0>::call_2(
        &HashElement::<Hash<OpIndex>, true, 0>::new(*f, seed),
        *(slot as *const OpIndex),
    )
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
    HashElement::<Hash<ObjectField>, true, 0>::call_2(
        &HashElement::<Hash<ObjectField>, true, 0>::new(*f, seed),
        *(slot as *const ObjectField),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_base_page(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const hash<*mut BasePage>;
    HashElement::<hash<*mut BasePage>, false, 8>::call_base_page(
        &HashElement::<hash<*mut BasePage>, false, 8>::new(*f, seed),
        *(slot as *const *mut BasePage),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_mutable_page(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashMutablePage;
    HashElement::<HashMutablePage, false, 8>::new(*f, seed).call_mutable_page(*(slot as *const *mut MutablePage))
}

pub unsafe fn type_erased_apply_to_slot_fn_heap_object(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const ObjectHasher;
    HashElement::<ObjectHasher, false, 8>::new(*f, seed).call_heap_object(*(slot as *const TaggedHeapObject))
}

pub unsafe fn type_erased_apply_to_slot_fn_string_tagged(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const ObjectHasher;
    HashElement::<ObjectHasher, false, 8>::new(*f, seed).call::<String>(*(slot as *const Tagged<String>))
}

pub unsafe fn type_erased_apply_to_slot_fn_js_object(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const ObjectHasher;
    HashElement::<ObjectHasher, false, 8>::new(*f, seed)
        .call_js_object(*(slot as *const TaggedUnion<UnionCppGCManagedBase>))
}
