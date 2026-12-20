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
// -----------------------------------------------------------------------------
// File: hash.h
// -----------------------------------------------------------------------------
//
// From third_party/abseil-cpp/absl/hash/internal/hash.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::turboshaft::index::{
    AbslHashValue_MixingHashState_BlockIndex_ref, AbslHashValue_MixingHashState_OptionalOpIndex_ref, BlockIndex,
    OpIndex, OptionalOpIndex,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MemoryAddress;
use crate::src::compiler::turboshaft::representations::MemoryRepresentation_Enum;
use crate::src::execution::isolate::Isolate;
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
    DefineNamedOwnGeneric, DeleteProperty, Deopt, EnsureWritableFastElements, ExtendPropertiesBackingStore,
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
    UpdateJSArrayLength, WeakMapPrototypeGet,
};
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEq_Hash, StringHash};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{
    CombineRaw, CombineRawImpl, Hash, HashImpl, HashImpl_pair_OpIndex_i32, HashImpl_string_view,
    HashSelect_HashValueProbe, HashSelect_HashValueProbe_pair_OpIndex_i32, HashSelect_HashValueProbe_string_view,
    HashSelect_UniquelyRepresentedProbe, HashStateBase_MixingHashState, HashWithSeed, Hash_pair_OpIndex_i32,
    Hash_string_view, MixingHashState,
};

impl HashWithSeed {
    #[inline]
    pub unsafe fn hash_Hash_mutrtcvoid(
        self,
        hasher: HashEq_Hash<*mut Isolate>,
        value: *const *mut rt::c_void,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_mutrtcvoid(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Abort_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Abort,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Abort_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_AllocateElementsArray_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut AllocateElementsArray,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_AllocateElementsArray_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_AllocationBlock_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut AllocationBlock,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_AllocationBlock_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ArgumentsElements_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ArgumentsElements,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ArgumentsElements_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ArgumentsLength_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ArgumentsLength,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ArgumentsLength_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_8534(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut AssertEscapeAnalysisElided,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_AssertEscapeAnalysisElided_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_AssertInt32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut AssertInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_AssertInt32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_AssertPeeled_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut AssertPeeled,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_AssertPeeled_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_AssertRangeFloat64_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut AssertRangeFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_AssertRangeFloat64_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_AssertRangeInt32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut AssertRangeInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_AssertRangeInt32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_AssumeMap_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut AssumeMap,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_AssumeMap_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_AssumeType_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut AssumeType,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_AssumeType_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_BigIntBinaryOperation_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BigIntBinaryOperation,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_BigIntBinaryOperation_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_BigIntCompare_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BigIntCompare,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_BigIntCompare_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_BigIntNegate_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BigIntNegate,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_BigIntNegate_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_BranchIfFloat64Compare_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BranchIfFloat64Compare,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_BranchIfFloat64Compare_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_BranchIfFloat64IsHole_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BranchIfFloat64IsHole,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_BranchIfFloat64IsHole_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_9382(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BranchIfFloat64IsUndefinedOrHole,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_59df(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_e218(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BranchIfFloat64ToBooleanTrue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_BranchIfFloat64ToBooleanTrue_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_8645(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BranchIfHoleyFloat64ToBooleanTrue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_be1d(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_8930(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BranchIfInt32BitwiseAndNonZero,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_7edf(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_BranchIfInt32Compare_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BranchIfInt32Compare,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_BranchIfInt32Compare_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_f8d8(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BranchIfInt32ToBooleanTrue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_BranchIfInt32ToBooleanTrue_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_707e(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BranchIfIntPtrToBooleanTrue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_BranchIfIntPtrToBooleanTrue_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_BranchIfJSReceiver_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BranchIfJSReceiver,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_BranchIfJSReceiver_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_BranchIfReferenceEqual_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BranchIfReferenceEqual,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_BranchIfReferenceEqual_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_BranchIfRootConstant_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BranchIfRootConstant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_BranchIfRootConstant_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_BranchIfSmi_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BranchIfSmi,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_BranchIfSmi_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_BranchIfToBooleanTrue_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BranchIfToBooleanTrue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_BranchIfToBooleanTrue_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_d0c2(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BranchIfTypedArrayBounds,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_BranchIfTypedArrayBounds_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_BranchIfUint32Compare_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BranchIfUint32Compare,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_BranchIfUint32Compare_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_BranchIfUndefinedOrNull_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BranchIfUndefinedOrNull,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_BranchIfUndefinedOrNull_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_BranchIfUndetectable_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BranchIfUndetectable,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_BranchIfUndetectable_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_d12b(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BuiltinStringFromCharCode,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_BuiltinStringFromCharCode_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_9a0a(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_4c28(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Call_ptr(self, hasher: HashEq_Hash<*mut NodeBase>, value: *mut Call, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Call_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CallBuiltin_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CallBuiltin,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CallBuiltin_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CallForwardVarargs_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CallForwardVarargs,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CallForwardVarargs_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CallKnownApiFunction_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CallKnownApiFunction,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CallKnownApiFunction_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CallKnownBuiltin_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CallKnownBuiltin,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CallKnownBuiltin_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CallKnownJSFunction_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CallKnownJSFunction,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CallKnownJSFunction_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CallRuntime_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CallRuntime,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CallRuntime_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CallSelf_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CallSelf,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CallSelf_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CallWithArrayLike_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CallWithArrayLike,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CallWithArrayLike_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CallWithSpread_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CallWithSpread,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CallWithSpread_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ee9e(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ChangeFloat64ToHoleyFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ChangeFloat64ToHoleyFloat64_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ChangeInt32ToFloat64_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ChangeInt32ToFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ChangeInt32ToFloat64_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_f80a(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ChangeInt32ToHoleyFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ChangeInt32ToHoleyFloat64_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ChangeIntPtrToFloat64_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ChangeIntPtrToFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ChangeIntPtrToFloat64_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ChangeUint32ToFloat64_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ChangeUint32ToFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ChangeUint32ToFloat64_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_a90b(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ChangeUint32ToHoleyFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ChangeUint32ToHoleyFloat64_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_5c89(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckCacheIndicesNotCleared,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckCacheIndicesNotCleared_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckConstructResult_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckConstructResult,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckConstructResult_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_7cc4(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckDerivedConstructResult,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckDerivedConstructResult_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckDetectableCallable_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckDetectableCallable,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckDetectableCallable_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckDynamicValue_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckDynamicValue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckDynamicValue_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckFloat64IsSmi_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckFloat64IsSmi,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckFloat64IsSmi_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckFloat64SameValue_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckFloat64SameValue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckFloat64SameValue_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckHeapObject_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckHeapObject,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckHeapObject_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckHoleyFloat64IsSmi_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckHoleyFloat64IsSmi,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckHoleyFloat64IsSmi_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_885a(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckHoleyFloat64NotHoleOrUndefined,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_e578(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckHomomorphicMap_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckHomomorphicMap,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckHomomorphicMap_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckInstanceType_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckInstanceType,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckInstanceType_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckInt32Condition_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckInt32Condition,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckInt32Condition_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckInt32IsSmi_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckInt32IsSmi,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckInt32IsSmi_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckIntPtrIsSmi_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckIntPtrIsSmi,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckIntPtrIsSmi_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckJSDataViewBounds_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckJSDataViewBounds,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckJSDataViewBounds_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ed45(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckJSReceiverOrNullOrUndefined,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_008e(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckMaglevType_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckMaglevType,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckMaglevType_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckMaps_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckMaps,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckMaps_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_bba5(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckMapsWithAlreadyLoadedMap,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_bdaf(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckMapsWithMigration_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckMapsWithMigration,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckMapsWithMigration_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_8369(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckMapsWithMigrationAndDeopt,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_1648(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckNotHole_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckNotHole,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckNotHole_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckNotUndefined_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckNotUndefined,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckNotUndefined_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckNumber_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckNumber,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckNumber_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckSmi_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckSmi,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckSmi_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckString_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckString,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckString_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckStringOrOddball_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckStringOrOddball,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckStringOrOddball_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_e54c(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckStringOrStringWrapper,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckStringOrStringWrapper_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckSymbol_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckSymbol,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckSymbol_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckTypedArrayBounds_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckTypedArrayBounds,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckTypedArrayBounds_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckTypedArrayValid_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckTypedArrayValid,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckTypedArrayValid_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckUint32IsSmi_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckUint32IsSmi,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckUint32IsSmi_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckValue_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckValue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckValue_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckValueEqualsInt32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckValueEqualsInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckValueEqualsInt32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckValueEqualsString_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckValueEqualsString,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckValueEqualsString_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckedFloat64ToInt32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedFloat64ToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedFloat64ToInt32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_36d7(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedFloat64ToSmiSizedInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_aaf0(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckedFloat64ToUint32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedFloat64ToUint32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedFloat64ToUint32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_e011(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedHoleyFloat64ToFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedHoleyFloat64ToFloat64_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_7282(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedHoleyFloat64ToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedHoleyFloat64ToInt32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ec79(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_f718(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_4b5f(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedHoleyFloat64ToUint32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedHoleyFloat64ToUint32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckedInt32ToUint32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedInt32ToUint32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedInt32ToUint32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckedIntPtrToInt32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedIntPtrToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedIntPtrToInt32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckedIntPtrToUint32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedIntPtrToUint32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedIntPtrToUint32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_b8b6(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedInternalizedString,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedInternalizedString_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_65d8(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedNumberOrOddballToFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_5249(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_513f(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedNumberOrOddballToHoleyFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_21cf(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_2dcc(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedNumberOrOddballToUint8Clamped,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_a9ef(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckedNumberToFloat64_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedNumberToFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedNumberToFloat64_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckedNumberToInt32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedNumberToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedNumberToInt32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckedObjectToIndex_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedObjectToIndex,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedObjectToIndex_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckedSmiDecrement_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedSmiDecrement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedSmiDecrement_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckedSmiIncrement_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedSmiIncrement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedSmiIncrement_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckedSmiSizedInt32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedSmiSizedInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedSmiSizedInt32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckedSmiTagFloat64_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedSmiTagFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedSmiTagFloat64_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_bfb6(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedSmiTagHoleyFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedSmiTagHoleyFloat64_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckedSmiTagInt32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedSmiTagInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedSmiTagInt32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckedSmiTagIntPtr_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedSmiTagIntPtr,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedSmiTagIntPtr_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckedSmiTagUint32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedSmiTagUint32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedSmiTagUint32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckedSmiUntag_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedSmiUntag,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedSmiUntag_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckedUint32ToInt32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckedUint32ToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckedUint32ToInt32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CheckpointedJump_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CheckpointedJump,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CheckpointedJump_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ConsStringMap_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ConsStringMap,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ConsStringMap_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ConstantGapMove_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ConstantGapMove,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ConstantGapMove_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Construct_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Construct,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Construct_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ConstructForwardVarargs_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ConstructForwardVarargs,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ConstructForwardVarargs_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ConstructWithSpread_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ConstructWithSpread,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ConstructWithSpread_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ConvertHoleToUndefined_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ConvertHoleToUndefined,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ConvertHoleToUndefined_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ConvertReceiver_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ConvertReceiver,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ConvertReceiver_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CreateArrayLiteral_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CreateArrayLiteral,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CreateArrayLiteral_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CreateClosure_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CreateClosure,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CreateClosure_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CreateFastArrayElements_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CreateFastArrayElements,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CreateFastArrayElements_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CreateFunctionContext_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CreateFunctionContext,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CreateFunctionContext_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CreateObjectLiteral_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CreateObjectLiteral,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CreateObjectLiteral_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_CreateRegExpLiteral_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CreateRegExpLiteral,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CreateRegExpLiteral_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_aad3(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CreateShallowArrayLiteral,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CreateShallowArrayLiteral_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_28a5(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut CreateShallowObjectLiteral,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_CreateShallowObjectLiteral_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Dead_ptr(self, hasher: HashEq_Hash<*mut NodeBase>, value: *mut Dead, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Dead_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_DeadValue_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut DeadValue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_DeadValue_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_DebugBreak_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut DebugBreak,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_DebugBreak_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_DefineKeyedOwnGeneric_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut DefineKeyedOwnGeneric,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_DefineKeyedOwnGeneric_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_DefineNamedOwnGeneric_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut DefineNamedOwnGeneric,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_DefineNamedOwnGeneric_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_DeleteProperty_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut DeleteProperty,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_DeleteProperty_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Deopt_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Deopt,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Deopt_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_195b(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut EnsureWritableFastElements,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_EnsureWritableFastElements_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_8333(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ExtendPropertiesBackingStore,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ExtendPropertiesBackingStore_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_FastCreateClosure_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut FastCreateClosure,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_FastCreateClosure_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64Abs_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64Abs,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64Abs_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64Add_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64Add,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64Add_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64Compare_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64Compare,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64Compare_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64Constant_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64Constant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64Constant_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_180d(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64CountLeadingZeros,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64CountLeadingZeros_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64Divide_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64Divide,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64Divide_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64Exponentiate_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64Exponentiate,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64Exponentiate_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64Ieee754Binary_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64Ieee754Binary,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64Ieee754Binary_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64Ieee754Unary_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64Ieee754Unary,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64Ieee754Unary_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64Max_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64Max,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64Max_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64Min_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64Min,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64Min_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64Modulus_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64Modulus,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64Modulus_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64Multiply_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64Multiply,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64Multiply_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64Negate_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64Negate,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64Negate_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64Round_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64Round,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64Round_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64RoundToFloat32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64RoundToFloat32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64RoundToFloat32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64SameValue_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64SameValue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64SameValue_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64SpeculateSafeAdd_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64SpeculateSafeAdd,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64SpeculateSafeAdd_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64Sqrt_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64Sqrt,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64Sqrt_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64Subtract_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64Subtract,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64Subtract_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64ToBoolean_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64ToBoolean,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64ToBoolean_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_7bef(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64ToSilencedFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64ToSilencedFloat64_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64ToString_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64ToString,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64ToString_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64ToTagged_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64ToTagged,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64ToTagged_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Float64ToUint8Clamped_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Float64ToUint8Clamped,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Float64ToUint8Clamped_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ForInNext_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ForInNext,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ForInNext_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ForInPrepare_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ForInPrepare,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ForInPrepare_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_FulfillPromise_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut FulfillPromise,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_FulfillPromise_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_FunctionEntryStackCheck_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut FunctionEntryStackCheck,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_FunctionEntryStackCheck_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GapMove_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GapMove,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GapMove_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_9709(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GeneratorRestoreRegister,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GeneratorRestoreRegister_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GeneratorStore_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GeneratorStore,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GeneratorStore_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GenericAdd_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericAdd,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericAdd_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GenericBitwiseAnd_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericBitwiseAnd,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericBitwiseAnd_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GenericBitwiseNot_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericBitwiseNot,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericBitwiseNot_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GenericBitwiseOr_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericBitwiseOr,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericBitwiseOr_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GenericBitwiseXor_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericBitwiseXor,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericBitwiseXor_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GenericDecrement_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericDecrement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericDecrement_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GenericDivide_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericDivide,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericDivide_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GenericEqual_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericEqual,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericEqual_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GenericExponentiate_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericExponentiate,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericExponentiate_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GenericGreaterThan_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericGreaterThan,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericGreaterThan_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_9896(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericGreaterThanOrEqual,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericGreaterThanOrEqual_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GenericIncrement_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericIncrement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericIncrement_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GenericLessThan_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericLessThan,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericLessThan_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GenericLessThanOrEqual_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericLessThanOrEqual,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericLessThanOrEqual_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GenericModulus_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericModulus,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericModulus_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GenericMultiply_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericMultiply,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericMultiply_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GenericNegate_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericNegate,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericNegate_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GenericShiftLeft_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericShiftLeft,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericShiftLeft_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GenericShiftRight_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericShiftRight,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericShiftRight_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_0fe1(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericShiftRightLogical,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericShiftRightLogical_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GenericStrictEqual_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericStrictEqual,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericStrictEqual_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GenericSubtract_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GenericSubtract,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GenericSubtract_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_8b33(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GetContinuationPreservedEmbedderData,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_9e2b(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GetIterator_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GetIterator,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GetIterator_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GetKeyedGeneric_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GetKeyedGeneric,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GetKeyedGeneric_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GetSecondReturnedValue_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GetSecondReturnedValue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GetSecondReturnedValue_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_GetTemplateObject_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut GetTemplateObject,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_GetTemplateObject_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_a90c(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut HandleNoHeapWritesInterrupt,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_HandleNoHeapWritesInterrupt_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_HasInPrototypeChain_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut HasInPrototypeChain,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_HasInPrototypeChain_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_HeapConstant_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut HeapConstant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_HeapConstant_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_HoleyFloat64Constant_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut HoleyFloat64Constant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_HoleyFloat64Constant_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_c7eb(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut HoleyFloat64IsUndefinedOrHole,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_9823(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_HoleyFloat64ToTagged_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut HoleyFloat64ToTagged,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_HoleyFloat64ToTagged_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Identity_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Identity,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Identity_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_InitialValue_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut InitialValue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_InitialValue_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_InlinedAllocation_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut InlinedAllocation,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_InlinedAllocation_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32AbsWithOverflow_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32AbsWithOverflow,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32AbsWithOverflow_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32Add_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32Add,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32Add_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32AddWithOverflow_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32AddWithOverflow,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32AddWithOverflow_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32BitwiseAnd_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32BitwiseAnd,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32BitwiseAnd_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32BitwiseNot_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32BitwiseNot,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32BitwiseNot_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32BitwiseOr_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32BitwiseOr,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32BitwiseOr_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32BitwiseXor_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32BitwiseXor,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32BitwiseXor_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32Compare_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32Compare,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32Compare_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32Constant_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32Constant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32Constant_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32CountLeadingZeros_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32CountLeadingZeros,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32CountLeadingZeros_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32Decrement_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32Decrement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32Decrement_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_a8f3(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32DecrementWithOverflow,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32DecrementWithOverflow_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32Divide_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32Divide,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32Divide_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32DivideWithOverflow_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32DivideWithOverflow,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32DivideWithOverflow_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32Increment_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32Increment,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32Increment_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_845e(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32IncrementWithOverflow,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32IncrementWithOverflow_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_c262(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32ModulusWithOverflow,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32ModulusWithOverflow_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32Multiply_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32Multiply,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32Multiply_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_eb4f(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32MultiplyOverflownBits,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32MultiplyOverflownBits_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_bbc8(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32MultiplyWithOverflow,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32MultiplyWithOverflow_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32NegateWithOverflow_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32NegateWithOverflow,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32NegateWithOverflow_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32ShiftLeft_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32ShiftLeft,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32ShiftLeft_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32ShiftRight_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32ShiftRight,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32ShiftRight_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32ShiftRightLogical_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32ShiftRightLogical,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32ShiftRightLogical_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32Subtract_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32Subtract,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32Subtract_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_4018(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32SubtractWithOverflow,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32SubtractWithOverflow_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32ToBoolean_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32ToBoolean,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32ToBoolean_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32ToNumber_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32ToNumber,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32ToNumber_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32ToString_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32ToString,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32ToString_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Int32ToUint8Clamped_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Int32ToUint8Clamped,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Int32ToUint8Clamped_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_IntPtrConstant_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut IntPtrConstant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_IntPtrConstant_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_IntPtrToBoolean_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut IntPtrToBoolean,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_IntPtrToBoolean_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_IntPtrToNumber_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut IntPtrToNumber,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_IntPtrToNumber_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Jump_ptr(self, hasher: HashEq_Hash<*mut NodeBase>, value: *mut Jump, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Jump_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_JumpLoop_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut JumpLoop,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_JumpLoop_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_LoadContextSlot_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadContextSlot,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LoadContextSlot_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_LoadContextSlotNoCells_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadContextSlotNoCells,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LoadContextSlotNoCells_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_LoadDataViewByteLength_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadDataViewByteLength,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LoadDataViewByteLength_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_LoadDataViewDataPointer_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadDataViewDataPointer,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LoadDataViewDataPointer_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_LoadDictionaryField_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadDictionaryField,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LoadDictionaryField_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_bd04(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadDoubleConstantTypedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_1b88(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_f3d1(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadDoubleDataViewElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LoadDoubleDataViewElement_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_3d46(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadDoubleTypedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LoadDoubleTypedArrayElement_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_LoadEnumCacheLength_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadEnumCacheLength,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LoadEnumCacheLength_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_LoadFixedArrayElement_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadFixedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LoadFixedArrayElement_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_5622(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadFixedDoubleArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LoadFixedDoubleArrayElement_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_LoadFloat64_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LoadFloat64_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_LoadGlobal_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadGlobal,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LoadGlobal_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_a658(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadHoleyFixedDoubleArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_8127(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_LoadInt32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LoadInt32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_15e0(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadInt32DataViewElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LoadInt32DataViewElement_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_7124(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadNamedFromSuperGeneric,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LoadNamedFromSuperGeneric_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_LoadNamedGeneric_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadNamedGeneric,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LoadNamedGeneric_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_f1a8(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadSignedIntConstantTypedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_8528(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_91c6(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadSignedIntTypedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_4d58(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_LoadTaggedField_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadTaggedField,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LoadTaggedField_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_acfb(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadTaggedFieldByFieldIndex,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LoadTaggedFieldByFieldIndex_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_LoadTypedArrayLength_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadTypedArrayLength,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LoadTypedArrayLength_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_61b4(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadUint32DataViewElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LoadUint32DataViewElement_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ba96(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadUnsignedIntConstantTypedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_3545(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_f073(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LoadUnsignedIntTypedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_036d(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_LogicalNot_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut LogicalNot,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_LogicalNot_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_1480(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut MajorGCForCompilerTesting,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_MajorGCForCompilerTesting_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_MapPrototypeGet_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut MapPrototypeGet,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_MapPrototypeGet_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_MapPrototypeGetInt32Key_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut MapPrototypeGetInt32Key,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_MapPrototypeGetInt32Key_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_MaybeGrowFastElements_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut MaybeGrowFastElements,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_MaybeGrowFastElements_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_MigrateMapIfNeeded_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut MigrateMapIfNeeded,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_MigrateMapIfNeeded_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_NewConsString_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut NewConsString,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_NewConsString_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_NumberToString_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut NumberToString,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_NumberToString_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ObjectIsArray_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ObjectIsArray,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ObjectIsArray_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Phi_ptr(self, hasher: HashEq_Hash<*mut NodeBase>, value: *mut Phi, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Phi_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ProcessWasmArgument_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ProcessWasmArgument,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ProcessWasmArgument_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_4c70(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ReduceInterruptBudgetForLoop,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ReduceInterruptBudgetForLoop_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_8e41(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ReduceInterruptBudgetForReturn,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_52c2(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_RegisterInput_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut RegisterInput,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_RegisterInput_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_RestLength_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut RestLength,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_RestLength_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Retain_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Retain,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Retain_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Return_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Return,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Return_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ReturnedValue_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ReturnedValue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ReturnedValue_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_RootConstant_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut RootConstant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_RootConstant_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_4935(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut SetContinuationPreservedEmbedderData,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_07d3(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_SetKeyedGeneric_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut SetKeyedGeneric,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_SetKeyedGeneric_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_SetNamedGeneric_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut SetNamedGeneric,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_SetNamedGeneric_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_SetPendingMessage_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut SetPendingMessage,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_SetPendingMessage_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_SetPrototypeHas_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut SetPrototypeHas,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_SetPrototypeHas_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_SmiConstant_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut SmiConstant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_SmiConstant_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_SmiToString_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut SmiToString,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_SmiToString_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ac6e(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreContextSlotWithWriteBarrier,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_e96e(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_1f4d(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreDoubleConstantTypedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_8f9b(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_7f71(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreDoubleDataViewElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StoreDoubleDataViewElement_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_3271(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreDoubleTypedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StoreDoubleTypedArrayElement_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_5bb3(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreFixedArrayElementNoWriteBarrier,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_e063(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_6d94(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreFixedArrayElementWithWriteBarrier,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_e147(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_afee(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreFixedDoubleArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StoreFixedDoubleArrayElement_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_e2f5(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreFixedDoubleArrayHole,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StoreFixedDoubleArrayHole_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_4d3f(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreFixedHoleyDoubleArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_c270(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_StoreFloat64_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StoreFloat64_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_StoreFloat64ContextCell_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreFloat64ContextCell,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StoreFloat64ContextCell_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_StoreGlobal_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreGlobal,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StoreGlobal_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_a346(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreInArrayLiteralGeneric,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StoreInArrayLiteralGeneric_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_StoreInt32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StoreInt32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_StoreInt32ContextCell_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreInt32ContextCell,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StoreInt32ContextCell_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_a1ef(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreInt32DataViewElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StoreInt32DataViewElement_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_bb7b(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreIntConstantTypedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_1c88(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_98ae(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreIntTypedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StoreIntTypedArrayElement_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_StoreMap_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreMap,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StoreMap_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_StoreSmiContextCell_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreSmiContextCell,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StoreSmiContextCell_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_db91(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreTaggedFieldNoWriteBarrier,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_674d(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_dd2e(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreTaggedFieldWithWriteBarrier,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_77a8(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_64e3(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StoreTrustedPointerFieldWithWriteBarrier,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_605c(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_StringAt_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StringAt,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StringAt_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_StringConcat_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StringConcat,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StringConcat_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_StringEqual_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StringEqual,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StringEqual_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_StringIndexOf_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StringIndexOf,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StringIndexOf_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_StringLength_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StringLength,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StringLength_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_StringLocaleCompareIntl_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StringLocaleCompareIntl,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StringLocaleCompareIntl_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_StringSlice_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StringSlice,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StringSlice_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_StringSubstring_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut StringSubstring,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_StringSubstring_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Switch_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Switch,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Switch_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_TaggedCountLeadingZeros_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TaggedCountLeadingZeros,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_TaggedCountLeadingZeros_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_TaggedEqual_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TaggedEqual,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_TaggedEqual_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_TaggedIndexConstant_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TaggedIndexConstant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_TaggedIndexConstant_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_TaggedNotEqual_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TaggedNotEqual,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_TaggedNotEqual_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_TestInstanceOf_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TestInstanceOf,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_TestInstanceOf_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_TestTypeOf_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TestTypeOf,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_TestTypeOf_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_TestUndetectable_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TestUndetectable,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_TestUndetectable_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Throw_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Throw,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Throw_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ThrowIfNotCallable_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ThrowIfNotCallable,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ThrowIfNotCallable_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_c5bd(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ThrowIfNotSuperConstructor,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ThrowIfNotSuperConstructor_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_b3a4(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ThrowReferenceErrorIfTdzHole,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ThrowReferenceErrorIfTdzHole_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_cca3(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_2149(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_317c(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ThrowSuperNotCalledIfTdzHole,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ThrowSuperNotCalledIfTdzHole_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ToBoolean_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ToBoolean,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ToBoolean_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ToBooleanLogicalNot_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ToBooleanLogicalNot,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ToBooleanLogicalNot_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ToName_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ToName,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ToName_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ToNumberOrNumeric_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ToNumberOrNumeric,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ToNumberOrNumeric_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ToObject_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ToObject,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ToObject_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ToString_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut ToString,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ToString_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_02b1(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TransitionAndStoreArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_5722(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_TransitionElementsKind_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TransitionElementsKind,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_TransitionElementsKind_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ea85(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TransitionElementsKindOrCheckMap,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_0ff0(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Trap_ptr(self, hasher: HashEq_Hash<*mut NodeBase>, value: *mut Trap, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Trap_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_5e35(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TruncateCheckedNumberAsSafeIntToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_8f90(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_d277(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TruncateCheckedNumberOrOddballToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ab92(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_3d0b(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TruncateFloat64AsSafeIntToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_8424(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_TruncateFloat64ToInt32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TruncateFloat64ToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_TruncateFloat64ToInt32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_db43(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TruncateHoleyFloat64AsSafeIntToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_4df3(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_3e1f(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TruncateHoleyFloat64ToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_TruncateHoleyFloat64ToInt32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_TruncateUint32ToInt32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TruncateUint32ToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_TruncateUint32ToInt32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_c021(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TruncateUnsafeNumberAsSafeIntToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_f9ad(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_c3cc(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TruncateUnsafeNumberOrOddballToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_0028(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_TrustedConstant_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TrustedConstant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_TrustedConstant_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_TurbofanStaticAssert_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut TurbofanStaticAssert,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_TurbofanStaticAssert_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Uint32Constant_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Uint32Constant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Uint32Constant_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Uint32ToNumber_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Uint32ToNumber,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Uint32ToNumber_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Uint32ToUint8Clamped_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut Uint32ToUint8Clamped,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Uint32ToUint8Clamped_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_c83f(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut UnsafeFloat64ToHoleyFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_UnsafeFloat64ToHoleyFloat64_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_UnsafeFloat64ToInt32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut UnsafeFloat64ToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_UnsafeFloat64ToInt32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_127d(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut UnsafeHoleyFloat64ToFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_UnsafeHoleyFloat64ToFloat64_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_fa75(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut UnsafeHoleyFloat64ToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_UnsafeHoleyFloat64ToInt32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_UnsafeInt32ToUint32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut UnsafeInt32ToUint32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_UnsafeInt32ToUint32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_165d(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut UnsafeNumberOrOddballToFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_f9de(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_0e22(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut UnsafeNumberOrOddballToHoleyFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_d26f(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_UnsafeNumberToFloat64_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut UnsafeNumberToFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_UnsafeNumberToFloat64_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_UnsafeSmiTagFloat64_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut UnsafeSmiTagFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_UnsafeSmiTagFloat64_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_2d18(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut UnsafeSmiTagHoleyFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_UnsafeSmiTagHoleyFloat64_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_UnsafeSmiTagInt32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut UnsafeSmiTagInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_UnsafeSmiTagInt32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_UnsafeSmiTagIntPtr_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut UnsafeSmiTagIntPtr,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_UnsafeSmiTagIntPtr_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_UnsafeSmiTagUint32_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut UnsafeSmiTagUint32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_UnsafeSmiTagUint32_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_UnsafeSmiUntag_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut UnsafeSmiUntag,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_UnsafeSmiUntag_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_UnwrapStringWrapper_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut UnwrapStringWrapper,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_UnwrapStringWrapper_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_UpdateJSArrayLength_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut UpdateJSArrayLength,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_UpdateJSArrayLength_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_WeakMapPrototypeGet_ptr(
        self,
        hasher: HashEq_Hash<*mut NodeBase>,
        value: *mut WeakMapPrototypeGet,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_WeakMapPrototypeGet_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_StringHash_const_i8_ptr(self, hasher: StringHash, value: *const i8, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed(basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(value), seed)
    }

    #[inline]
    pub unsafe fn hash_StringHash_string(
        self,
        hasher: StringHash,
        value: *const basic_string<i8>,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed(<basic_string<i8>>::to_string_view(value), seed)
    }

    #[inline]
    pub unsafe fn hash_StringHash_string_view(
        self,
        hasher: StringHash,
        value: basic_string_view<i8, char_traits_i8>,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_i32_i32(self, hasher: Hash<i32>, value: i32, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<i32> { _empty: 0, _of: std::marker::PhantomData }.hash_with_seed_i32_ref(value, seed)
    }

    #[inline]
    pub unsafe fn hash_1acb(self, hasher: Hash_pair_OpIndex_i32, value: pair<OpIndex, i32>, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl_pair_OpIndex_i32 { _empty: 0, _of: std::marker::PhantomData }
            .hash_with_seed_pair_OpIndex_i32_ref(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_string_view_string_view(
        self,
        hasher: Hash_string_view,
        value: basic_string_view<i8, char_traits_i8>,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl_string_view { _empty: 0, _of: std::marker::PhantomData }.hash_with_seed_string_view_ref(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_u32_u32(self, hasher: Hash<u32>, value: u32, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<u32> { _empty: 0, _of: std::marker::PhantomData }.hash_with_seed_u32_ref(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_usize_usize(self, hasher: Hash<usize>, value: usize, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<usize> { _empty: 0, _of: std::marker::PhantomData }.hash_with_seed_usize_ref(value, seed)
    }

    #[inline]
    pub unsafe fn hash_8594(self, hasher: Hash<WasmCodePointer>, value: WasmCodePointer, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<WasmCodePointer> { _empty: 0, _of: std::marker::PhantomData }
            .hash_with_seed_WasmCodePointer_ref(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_BlockIndex_BlockIndex(
        self,
        hasher: Hash<BlockIndex>,
        value: BlockIndex,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<BlockIndex> { _empty: 0, _of: std::marker::PhantomData }.hash_with_seed_BlockIndex_ref(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_MemoryAddress_MemoryAddress(
        self,
        hasher: Hash<MemoryAddress>,
        value: *const MemoryAddress,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<MemoryAddress> { _empty: 0, _of: std::marker::PhantomData }
            .hash_with_seed_MemoryAddress_ref(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_OpIndex_OpIndex(self, hasher: Hash<OpIndex>, value: OpIndex, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<OpIndex> { _empty: 0, _of: std::marker::PhantomData }.hash_with_seed_OpIndex_ref(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_ObjectField_ObjectField(
        self,
        hasher: Hash<ObjectField>,
        value: ObjectField,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<ObjectField> { _empty: 0, _of: std::marker::PhantomData }.hash_with_seed_ObjectField_ref(value, seed)
    }
}

/// Convenience function that combines `hash_state` with the byte representation
/// of `value`.
pub unsafe fn hash_bytes_MixingHashState_u8_0(hash_state: MixingHashState, value: *const u8) -> MixingHashState {
    let start = value;
    let v = *start as usize;
    rt::zeroed!(CombineRaw).call_MixingHashState(hash_state, v)
}

pub unsafe fn hash_bytes_MixingHashState_Enum_0(
    hash_state: MixingHashState,
    value: *const MemoryRepresentation_Enum,
) -> MixingHashState {
    let start = value as *const u8;
    let v = *start as usize;
    rt::zeroed!(CombineRaw).call_MixingHashState(hash_state, v)
}

/// AbslHashValue() for hashing pointers
pub unsafe fn AbslHashValue_MixingHashState_b5e7(
    hash_state: MixingHashState,
    ptr: *mut InlinedAllocation,
) -> MixingHashState {
    let v = ptr as usize;
    // Due to alignment, pointers tend to have low bits as zero, and the next few
    // bits follow a pattern since they are also multiples of some base value.
    // The PointerAlignment test verifies that our mixing is good enough to handle
    // these cases.
    HashStateBase_MixingHashState::combine_usize(hash_state, &raw const v)
}

// -----------------------------------------------------------------------------
// AbslHashValue for Composite Types
// -----------------------------------------------------------------------------

/// AbslHashValue() for hashing pairs
pub unsafe fn AbslHashValue_MixingHashState_OpIndex_i32(
    hash_state: MixingHashState,
    p: *const pair<OpIndex, i32>,
) -> MixingHashState {
    HashStateBase_MixingHashState::combine_OpIndex_i32(hash_state, (*p).first, &raw const (*p).second)
}

// -----------------------------------------------------------------------------
// AbslHashValue for String-Like Types
// -----------------------------------------------------------------------------

/// AbslHashValue for hashing strings
///
/// All the string-like types supported here provide the same hash expansion for
/// the same character sequence. These types are:
///
///  - `absl::Cord`
///  - `std::string` (and std::basic_string<T, std::char_traits<T>, A> for
///      any allocator A and any T in {char, wchar_t, char8_t, char16_t,
///      char32_t})
///  - `absl::string_view`, `std::string_view`, `std::wstring_view`,
///    `std::u8string_view`, `std::u16string_view`, and `std::u32_string_view`.
///
/// For simplicity, we currently support only strings built on `char`, `wchar_t`,
/// `char8_t`, `char16_t`, or `char32_t`. This support may be broadened, if
/// necessary, but with some caution - this overload would misbehave in cases
/// where the traits' `eq()` member isn't equivalent to `==` on the underlying
/// character type.
pub unsafe fn AbslHashValue_MixingHashState(
    hash_state: MixingHashState,
    str_: basic_string_view<i8, char_traits_i8>,
) -> MixingHashState {
    HashStateBase_MixingHashState::combine_contiguous_i8(hash_state, str_.data(), str_.size())
}

// -----------------------------------------------------------------------------

/// Mixes all values in the range [data, data+size) into the hash state.
/// This overload accepts only uniquely-represented types, and hashes them by
/// hashing the entire range of bytes.
pub unsafe fn hash_range_or_bytes_MixingHashState_i8(
    hash_state: MixingHashState,
    data: *const i8,
    size: usize,
) -> MixingHashState {
    let bytes = data as *const u8;
    MixingHashState::combine_contiguous(hash_state, bytes, size_of::<i8>() * size)
}

impl HashSelect_UniquelyRepresentedProbe {
    #[inline]
    pub unsafe fn Invoke_MixingHashState_u8(state: MixingHashState, value: *const u8) -> MixingHashState {
        hash_bytes_MixingHashState_u8_0(state, value)
    }

    #[inline]
    pub unsafe fn Invoke_MixingHashState_Enum(
        state: MixingHashState,
        value: *const MemoryRepresentation_Enum,
    ) -> MixingHashState {
        hash_bytes_MixingHashState_Enum_0(state, value)
    }
}

impl HashSelect_HashValueProbe_pair_OpIndex_i32 {
    /// The std::conditional_t<false, H, T> test is to enable SFINAE by making T
    /// be a dependent type.
    #[inline]
    pub unsafe fn Invoke_MixingHashState_pair_OpIndex_i32(
        state: MixingHashState,
        value: pair<OpIndex, i32>,
    ) -> MixingHashState {
        AbslHashValue_MixingHashState_OpIndex_i32(state, &raw const value)
    }
}

impl HashSelect_HashValueProbe_string_view {
    #[inline]
    pub unsafe fn Invoke_MixingHashState_string_view(
        state: MixingHashState,
        value: basic_string_view<i8, char_traits_i8>,
    ) -> MixingHashState {
        AbslHashValue_MixingHashState(state, value)
    }
}

impl HashSelect_HashValueProbe<WasmCodePointer> {
    #[inline]
    pub unsafe fn Invoke_MixingHashState_WasmCodePointer(
        state: MixingHashState,
        value: WasmCodePointer,
    ) -> MixingHashState {
        crate::src::copies::common::globals::AbslHashValue_MixingHashState(state, value)
    }
}

impl HashSelect_HashValueProbe<BlockIndex> {
    #[inline]
    pub unsafe fn Invoke_MixingHashState_BlockIndex(state: MixingHashState, value: BlockIndex) -> MixingHashState {
        AbslHashValue_MixingHashState_BlockIndex_ref(state, &raw const value)
    }
}

impl HashSelect_HashValueProbe<MemoryAddress> {
    #[inline]
    pub unsafe fn Invoke_MixingHashState_MemoryAddress_ref(
        state: MixingHashState,
        value: *const MemoryAddress,
    ) -> MixingHashState {
        crate::src::compiler::turboshaft::late_load_elimination_reducer::AbslHashValue_MixingHashState(state, value)
    }
}

impl HashSelect_HashValueProbe<OpIndex> {
    #[inline]
    pub unsafe fn Invoke_MixingHashState_OpIndex(state: MixingHashState, value: OpIndex) -> MixingHashState {
        crate::src::compiler::turboshaft::index::AbslHashValue_MixingHashState(state, &raw const value)
    }
}

impl HashSelect_HashValueProbe<OptionalOpIndex> {
    #[inline]
    pub unsafe fn Invoke_MixingHashState_OptionalOpIndex(
        state: MixingHashState,
        value: OptionalOpIndex,
    ) -> MixingHashState {
        AbslHashValue_MixingHashState_OptionalOpIndex_ref(state, &raw const value)
    }
}

impl HashSelect_HashValueProbe<*mut InlinedAllocation> {
    #[inline]
    pub unsafe fn Invoke_MixingHashState_InlinedAllocation_ptr(
        state: MixingHashState,
        value: *mut InlinedAllocation,
    ) -> MixingHashState {
        AbslHashValue_MixingHashState_b5e7(state, value)
    }
}

impl HashSelect_HashValueProbe<ObjectField> {
    #[inline]
    pub unsafe fn Invoke_MixingHashState_ObjectField(state: MixingHashState, value: ObjectField) -> MixingHashState {
        crate::src::maglev::turbolev_escape_analysis::AbslHashValue_MixingHashState(state, &raw const value)
    }
}

impl MixingHashState {
    /// For performance reasons in non-opt mode, we specialize this for
    /// integral types.
    /// Otherwise we would be instantiating and calling dozens of functions for
    /// something that is just one multiplication and a couple xor's.
    /// The result should be the same as running the whole algorithm, but faster.
    #[inline]
    pub unsafe fn hash_with_seed_u32_0(value: u32, seed: usize) -> usize {
        // Special case for `bool`, which `make_unsigned` does not support.
        CombineRawImpl(seed, value as usize)
    }

    #[inline]
    pub unsafe fn hash_with_seed_usize_0(value: usize, seed: usize) -> usize {
        // Special case for `bool`, which `make_unsigned` does not support.
        CombineRawImpl(seed, value)
    }

    #[inline]
    pub unsafe fn hash_with_seed_pair_OpIndex_i32_0(value: pair<OpIndex, i32>, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_pair_OpIndex_i32(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_view_0(value: basic_string_view<i8, char_traits_i8>, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_string_view(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_WasmCodePointer_0(value: WasmCodePointer, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_WasmCodePointer(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_BlockIndex_0(value: BlockIndex, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_BlockIndex(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_MemoryAddress_0(value: *const MemoryAddress, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_MemoryAddress(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_OpIndex_0(value: OpIndex, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_OpIndex(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_ObjectField_0(value: ObjectField, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_ObjectField(Self::new(seed), value).state_
    }
}

impl HashImpl<i32> {
    #[inline]
    pub unsafe fn hash_with_seed_i32_ref(self, value: i32, seed: usize) -> usize {
        MixingHashState::hash_with_seed_i32_0(value, seed)
    }
}

impl HashImpl_pair_OpIndex_i32 {
    #[inline]
    pub unsafe fn hash_with_seed_pair_OpIndex_i32_ref(self, value: pair<OpIndex, i32>, seed: usize) -> usize {
        MixingHashState::hash_with_seed_pair_OpIndex_i32_0(value, seed)
    }
}

impl HashImpl_string_view {
    #[inline]
    pub unsafe fn hash_with_seed_string_view_ref(
        self,
        value: basic_string_view<i8, char_traits_i8>,
        seed: usize,
    ) -> usize {
        MixingHashState::hash_with_seed_string_view_0(value, seed)
    }
}

impl HashImpl<u32> {
    #[inline]
    pub unsafe fn hash_with_seed_u32_ref(self, value: u32, seed: usize) -> usize {
        MixingHashState::hash_with_seed_u32_0(value, seed)
    }
}

impl HashImpl<usize> {
    #[inline]
    pub unsafe fn hash_with_seed_usize_ref(self, value: usize, seed: usize) -> usize {
        MixingHashState::hash_with_seed_usize_0(value, seed)
    }
}

impl HashImpl<WasmCodePointer> {
    #[inline]
    pub unsafe fn hash_with_seed_WasmCodePointer_ref(self, value: WasmCodePointer, seed: usize) -> usize {
        MixingHashState::hash_with_seed_WasmCodePointer_0(value, seed)
    }
}

impl HashImpl<BlockIndex> {
    #[inline]
    pub unsafe fn hash_with_seed_BlockIndex_ref(self, value: BlockIndex, seed: usize) -> usize {
        MixingHashState::hash_with_seed_BlockIndex_0(value, seed)
    }
}

impl HashImpl<MemoryAddress> {
    #[inline]
    pub unsafe fn hash_with_seed_MemoryAddress_ref(self, value: *const MemoryAddress, seed: usize) -> usize {
        MixingHashState::hash_with_seed_MemoryAddress_0(value, seed)
    }
}

impl HashImpl<OpIndex> {
    #[inline]
    pub unsafe fn hash_with_seed_OpIndex_ref(self, value: OpIndex, seed: usize) -> usize {
        MixingHashState::hash_with_seed_OpIndex_0(value, seed)
    }
}

impl HashImpl<ObjectField> {
    #[inline]
    pub unsafe fn hash_with_seed_ObjectField_ref(self, value: ObjectField, seed: usize) -> usize {
        MixingHashState::hash_with_seed_ObjectField_0(value, seed)
    }
}

impl Hash<OpIndex> {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

impl HashStateBase_MixingHashState {
    /// Combines an arbitrary number of values into a hash state, returning the
    /// updated state.
    ///
    /// Each of the value types `T` must be separately hashable by the Abseil
    /// hashing framework.
    ///
    /// NOTE:
    ///
    ///   state = H::combine(std::move(state), value1, value2, value3);
    ///
    /// is guaranteed to produce the same hash expansion as:
    ///
    ///   state = H::combine(std::move(state), value1);
    ///   state = H::combine(std::move(state), value2);
    ///   state = H::combine(std::move(state), value3);
    pub unsafe fn combine_i32_u8_Enum(
        state: MixingHashState,
        value: *const i32,
        values: *const u8,
        values_4: *const MemoryRepresentation_Enum,
    ) -> MixingHashState {
        Self::combine_u8_Enum(HashSelect_UniquelyRepresentedProbe::Invoke::<i32>(state, value), values, values_4)
    }

    pub unsafe fn combine_pair_OpIndex_i32(state: MixingHashState, value: pair<OpIndex, i32>) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_pair_OpIndex_i32::Invoke_MixingHashState_pair_OpIndex_i32(state, value))
    }

    pub unsafe fn combine_string_view(
        state: MixingHashState,
        value: basic_string_view<i8, char_traits_i8>,
    ) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_string_view::Invoke_MixingHashState_string_view(state, value))
    }

    pub unsafe fn combine_u8_Enum(
        state: MixingHashState,
        value: *const u8,
        values: *const MemoryRepresentation_Enum,
    ) -> MixingHashState {
        Self::combine_Enum(HashSelect_UniquelyRepresentedProbe::Invoke_MixingHashState_u8(state, value), values)
    }

    pub unsafe fn combine_WasmCodePointer(state: MixingHashState, value: WasmCodePointer) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe::<WasmCodePointer>::Invoke_MixingHashState_WasmCodePointer(
            state, value,
        ))
    }

    pub unsafe fn combine_BlockIndex(state: MixingHashState, value: BlockIndex) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe::<BlockIndex>::Invoke_MixingHashState_BlockIndex(state, value))
    }

    pub unsafe fn combine_MemoryAddress(state: MixingHashState, value: *const MemoryAddress) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe::<MemoryAddress>::Invoke_MixingHashState_MemoryAddress_ref(
            state, value,
        ))
    }

    pub unsafe fn combine_Enum(state: MixingHashState, value: *const MemoryRepresentation_Enum) -> MixingHashState {
        Self::combine(HashSelect_UniquelyRepresentedProbe::Invoke_MixingHashState_Enum(state, value))
    }

    pub unsafe fn combine_OpIndex_i32(state: MixingHashState, value: OpIndex, values: *const i32) -> MixingHashState {
        Self::hash_internal_combine_MixingHashState_T_1676_a7deb::<i32>(
            HashSelect_HashValueProbe::<OpIndex>::Invoke_MixingHashState_OpIndex(state, value),
            values,
        )
    }

    pub unsafe fn combine_OpIndex_4519(
        state: MixingHashState,
        value: OpIndex,
        values: OptionalOpIndex,
        values_4: *const i32,
        values_5: *const u8,
        values_6: *const MemoryRepresentation_Enum,
    ) -> MixingHashState {
        Self::combine_OptionalOpIndex_i32_u8_Enum(
            HashSelect_HashValueProbe::<OpIndex>::Invoke_MixingHashState_OpIndex(state, value),
            values,
            values_4,
            values_5,
            values_6,
        )
    }

    pub unsafe fn combine_OpIndex(state: MixingHashState, value: OpIndex) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe::<OpIndex>::Invoke_MixingHashState_OpIndex(state, value))
    }

    pub unsafe fn combine_OptionalOpIndex_i32_u8_Enum(
        state: MixingHashState,
        value: OptionalOpIndex,
        values: *const i32,
        values_4: *const u8,
        values_5: *const MemoryRepresentation_Enum,
    ) -> MixingHashState {
        Self::combine_i32_u8_Enum(
            HashSelect_HashValueProbe::<OptionalOpIndex>::Invoke_MixingHashState_OptionalOpIndex(state, value),
            values,
            values_4,
            values_5,
        )
    }

    pub unsafe fn combine_InlinedAllocation_ptr_i32(
        state: MixingHashState,
        value: *mut InlinedAllocation,
        values: *const i32,
    ) -> MixingHashState {
        Self::hash_internal_combine_MixingHashState_T_1676_a7deb::<i32>(
            HashSelect_HashValueProbe::<*mut InlinedAllocation>::Invoke_MixingHashState_InlinedAllocation_ptr(
                state, value,
            ),
            values,
        )
    }

    pub unsafe fn combine_ObjectField(state: MixingHashState, value: ObjectField) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe::<ObjectField>::Invoke_MixingHashState_ObjectField(state, value))
    }

    /// Combines a contiguous array of `size` elements into a hash state, returning
    /// the updated state.
    ///
    /// NOTE:
    ///
    ///   state = H::combine_contiguous(std::move(state), data, size);
    ///
    /// is NOT guaranteed to produce the same hash expansion as a for-loop (it may
    /// perform internal optimizations).  If you need this guarantee, use the
    /// for-loop instead.
    pub unsafe fn combine_contiguous_i8(state: MixingHashState, data: *const i8, size: usize) -> MixingHashState {
        hash_range_or_bytes_MixingHashState_i8(state, data, size)
    }
}
