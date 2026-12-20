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

use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::pair;
use crate::src::compiler::turboshaft::index::{OpIndex, OptionalOpIndex};
use crate::src::compiler::turboshaft::representations::MemoryRepresentationEnum;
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
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqHash, StringHash};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{
    CombineRaw, Hash, HashImpl, HashSelectHashValueProbe, HashSelectHashValueProbeOpIndex, HashStateBase, HashWithSeed,
    MixingHashState, UniquelyRepresentedProbe, combine_raw_impl,
};

impl HashWithSeed {
    #[inline]
    pub unsafe fn hash_mutrtcvoid(
        self,
        hasher: HashEqHash<*mut Isolate>,
        value: *const *mut rt::c_void,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_mutrtcvoid(value, seed)
    }

    #[inline]
    pub unsafe fn hash_abort(self, hasher: HashEqHash<*mut NodeBase>, value: *mut Abort, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_abort(value, seed)
    }

    #[inline]
    pub unsafe fn hash_allocate_elements_array(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut AllocateElementsArray,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_allocate_elements_array(value, seed)
    }

    #[inline]
    pub unsafe fn hash_allocation_block(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut AllocationBlock,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_allocation_block(value, seed)
    }

    #[inline]
    pub unsafe fn hash_arguments_elements(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ArgumentsElements,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_arguments_elements(value, seed)
    }

    #[inline]
    pub unsafe fn hash_arguments_length(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ArgumentsLength,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_arguments_length(value, seed)
    }

    #[inline]
    pub unsafe fn hash_assert_escape_analysis_elided(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut AssertEscapeAnalysisElided,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_assert_escape_analysis_elided(value, seed)
    }

    #[inline]
    pub unsafe fn hash_assert_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut AssertInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_assert_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_assert_peeled(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut AssertPeeled,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_assert_peeled(value, seed)
    }

    #[inline]
    pub unsafe fn hash_assert_range_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut AssertRangeFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_assert_range_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_assert_range_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut AssertRangeInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_assert_range_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_assume_map(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut AssumeMap,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_assume_map(value, seed)
    }

    #[inline]
    pub unsafe fn hash_assume_type(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut AssumeType,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_assume_type(value, seed)
    }

    #[inline]
    pub unsafe fn hash_bigint_binary_operation(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BigIntBinaryOperation,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_bigint_binary_operation(value, seed)
    }

    #[inline]
    pub unsafe fn hash_bigint_compare(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BigIntCompare,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_bigint_compare(value, seed)
    }

    #[inline]
    pub unsafe fn hash_bigint_negate(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BigIntNegate,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_bigint_negate(value, seed)
    }

    #[inline]
    pub unsafe fn hash_branch_if_float64_compare(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BranchIfFloat64Compare,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_branch_if_float64_compare(value, seed)
    }

    #[inline]
    pub unsafe fn hash_branch_if_float64_is_hole(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BranchIfFloat64IsHole,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_branch_if_float64_is_hole(value, seed)
    }

    #[inline]
    pub unsafe fn hash_branch_if_float64_is_undefined_or_hole(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BranchIfFloat64IsUndefinedOrHole,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_branch_if_float64_is_undefined_or_hole(value, seed)
    }

    #[inline]
    pub unsafe fn hash_branch_if_float64_to_boolean_true(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BranchIfFloat64ToBooleanTrue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_branch_if_float64_to_boolean_true(value, seed)
    }

    #[inline]
    pub unsafe fn hash_branch_if_holey_float64_to_boolean_true(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BranchIfHoleyFloat64ToBooleanTrue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_branch_if_holey_float64_to_boolean_true(value, seed)
    }

    #[inline]
    pub unsafe fn hash_branch_if_int32_bitwise_and_non_zero(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BranchIfInt32BitwiseAndNonZero,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_branch_if_int32_bitwise_and_non_zero(value, seed)
    }

    #[inline]
    pub unsafe fn hash_branch_if_int32_compare(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BranchIfInt32Compare,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_branch_if_int32_compare(value, seed)
    }

    #[inline]
    pub unsafe fn hash_branch_if_int32_to_boolean_true(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BranchIfInt32ToBooleanTrue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_branch_if_int32_to_boolean_true(value, seed)
    }

    #[inline]
    pub unsafe fn hash_branch_if_int_ptr_to_boolean_true(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BranchIfIntPtrToBooleanTrue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_branch_if_int_ptr_to_boolean_true(value, seed)
    }

    #[inline]
    pub unsafe fn hash_branch_if_js_receiver(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BranchIfJSReceiver,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_branch_if_js_receiver(value, seed)
    }

    #[inline]
    pub unsafe fn hash_branch_if_reference_equal(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BranchIfReferenceEqual,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_branch_if_reference_equal(value, seed)
    }

    #[inline]
    pub unsafe fn hash_branch_if_root_constant(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BranchIfRootConstant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_branch_if_root_constant(value, seed)
    }

    #[inline]
    pub unsafe fn hash_branch_if_smi(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BranchIfSmi,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_branch_if_smi(value, seed)
    }

    #[inline]
    pub unsafe fn hash_branch_if_to_boolean_true(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BranchIfToBooleanTrue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_branch_if_to_boolean_true(value, seed)
    }

    #[inline]
    pub unsafe fn hash_branch_if_typed_array_bounds(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BranchIfTypedArrayBounds,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_branch_if_typed_array_bounds(value, seed)
    }

    #[inline]
    pub unsafe fn hash_branch_if_uint32_compare(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BranchIfUint32Compare,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_branch_if_uint32_compare(value, seed)
    }

    #[inline]
    pub unsafe fn hash_branch_if_undefined_or_null(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BranchIfUndefinedOrNull,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_branch_if_undefined_or_null(value, seed)
    }

    #[inline]
    pub unsafe fn hash_branch_if_undetectable(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BranchIfUndetectable,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_branch_if_undetectable(value, seed)
    }

    #[inline]
    pub unsafe fn hash_builtin_string_from_char_code(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BuiltinStringFromCharCode,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_builtin_string_from_char_code(value, seed)
    }

    #[inline]
    pub unsafe fn hash_builtin_string_prototype_char_code_or_code_point_at(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_builtin_string_prototype_char_code_or_code_point_at(value, seed)
    }

    #[inline]
    pub unsafe fn hash_call(self, hasher: HashEqHash<*mut NodeBase>, value: *mut Call, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_call(value, seed)
    }

    #[inline]
    pub unsafe fn hash_call_builtin(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CallBuiltin,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_call_builtin(value, seed)
    }

    #[inline]
    pub unsafe fn hash_call_forward_varargs(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CallForwardVarargs,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_call_forward_varargs(value, seed)
    }

    #[inline]
    pub unsafe fn hash_call_known_api_function(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CallKnownApiFunction,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_call_known_api_function(value, seed)
    }

    #[inline]
    pub unsafe fn hash_call_known_builtin(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CallKnownBuiltin,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_call_known_builtin(value, seed)
    }

    #[inline]
    pub unsafe fn hash_call_known_js_function(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CallKnownJSFunction,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_call_known_js_function(value, seed)
    }

    #[inline]
    pub unsafe fn hash_call_runtime(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CallRuntime,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_call_runtime(value, seed)
    }

    #[inline]
    pub unsafe fn hash_call_self(self, hasher: HashEqHash<*mut NodeBase>, value: *mut CallSelf, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_call_self(value, seed)
    }

    #[inline]
    pub unsafe fn hash_call_with_array_like(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CallWithArrayLike,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_call_with_array_like(value, seed)
    }

    #[inline]
    pub unsafe fn hash_call_with_spread(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CallWithSpread,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_call_with_spread(value, seed)
    }

    #[inline]
    pub unsafe fn hash_change_float64_to_holey_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ChangeFloat64ToHoleyFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_change_float64_to_holey_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_change_int32_to_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ChangeInt32ToFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_change_int32_to_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_change_int32_to_holey_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ChangeInt32ToHoleyFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_change_int32_to_holey_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_change_int_ptr_to_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ChangeIntPtrToFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_change_int_ptr_to_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_change_uint32_to_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ChangeUint32ToFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_change_uint32_to_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_change_uint32_to_holey_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ChangeUint32ToHoleyFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_change_uint32_to_holey_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_cache_indices_not_cleared(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckCacheIndicesNotCleared,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_cache_indices_not_cleared(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_construct_result(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckConstructResult,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_construct_result(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_derived_construct_result(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckDerivedConstructResult,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_derived_construct_result(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_detectable_callable(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckDetectableCallable,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_detectable_callable(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_dynamic_value(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckDynamicValue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_dynamic_value(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_float64_is_smi(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckFloat64IsSmi,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_float64_is_smi(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_float64_same_value(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckFloat64SameValue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_float64_same_value(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_heap_object(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckHeapObject,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_heap_object(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_holey_float64_is_smi(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckHoleyFloat64IsSmi,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_holey_float64_is_smi(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_holey_float64_not_hole_or_undefined(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckHoleyFloat64NotHoleOrUndefined,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_holey_float64_not_hole_or_undefined(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_homomorphic_map(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckHomomorphicMap,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_homomorphic_map(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_instance_type(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckInstanceType,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_instance_type(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_int32_condition(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckInt32Condition,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_int32_condition(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_int32_is_smi(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckInt32IsSmi,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_int32_is_smi(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_int_ptr_is_smi(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckIntPtrIsSmi,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_int_ptr_is_smi(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_js_data_view_bounds(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckJSDataViewBounds,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_js_data_view_bounds(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_js_receiver_or_null_or_undefined(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckJSReceiverOrNullOrUndefined,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_js_receiver_or_null_or_undefined(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_maglev_type(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckMaglevType,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_maglev_type(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_maps(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckMaps,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_maps(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_maps_with_already_loaded_map(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckMapsWithAlreadyLoadedMap,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_maps_with_already_loaded_map(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_maps_with_migration(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckMapsWithMigration,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_maps_with_migration(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_maps_with_migration_and_deopt(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckMapsWithMigrationAndDeopt,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_maps_with_migration_and_deopt(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_not_hole(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckNotHole,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_not_hole(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_not_undefined(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckNotUndefined,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_not_undefined(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_number(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckNumber,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_number(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_smi(self, hasher: HashEqHash<*mut NodeBase>, value: *mut CheckSmi, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_smi(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_string(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckString,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_string(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_string_or_oddball(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckStringOrOddball,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_string_or_oddball(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_string_or_string_wrapper(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckStringOrStringWrapper,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_string_or_string_wrapper(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_symbol(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckSymbol,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_symbol(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_typed_array_bounds(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckTypedArrayBounds,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_typed_array_bounds(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_typed_array_valid(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckTypedArrayValid,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_typed_array_valid(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_uint32_is_smi(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckUint32IsSmi,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_uint32_is_smi(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_value(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckValue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_value(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_value_equals_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckValueEqualsInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_value_equals_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_check_value_equals_string(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckValueEqualsString,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_check_value_equals_string(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_float64_to_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedFloat64ToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_float64_to_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_float64_to_smi_sized_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedFloat64ToSmiSizedInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_float64_to_smi_sized_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_float64_to_uint32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedFloat64ToUint32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_float64_to_uint32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_holey_float64_to_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedHoleyFloat64ToFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_holey_float64_to_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_holey_float64_to_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedHoleyFloat64ToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_holey_float64_to_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_holey_float64_to_smi_sized_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_holey_float64_to_smi_sized_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_holey_float64_to_uint32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedHoleyFloat64ToUint32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_holey_float64_to_uint32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_int32_to_uint32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedInt32ToUint32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_int32_to_uint32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_int_ptr_to_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedIntPtrToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_int_ptr_to_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_int_ptr_to_uint32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedIntPtrToUint32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_int_ptr_to_uint32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_internalized_string(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedInternalizedString,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_internalized_string(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_number_or_oddball_to_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedNumberOrOddballToFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_number_or_oddball_to_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_number_or_oddball_to_holey_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedNumberOrOddballToHoleyFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_number_or_oddball_to_holey_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_number_or_oddball_to_uint8_clamped(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedNumberOrOddballToUint8Clamped,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_number_or_oddball_to_uint8_clamped(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_number_to_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedNumberToFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_number_to_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_number_to_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedNumberToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_number_to_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_object_to_index(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedObjectToIndex,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_object_to_index(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_smi_decrement(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedSmiDecrement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_smi_decrement(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_smi_increment(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedSmiIncrement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_smi_increment(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_smi_sized_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedSmiSizedInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_smi_sized_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_smi_tag_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedSmiTagFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_smi_tag_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_smi_tag_holey_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedSmiTagHoleyFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_smi_tag_holey_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_smi_tag_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedSmiTagInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_smi_tag_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_smi_tag_int_ptr(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedSmiTagIntPtr,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_smi_tag_int_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_smi_tag_uint32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedSmiTagUint32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_smi_tag_uint32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_smi_untag(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedSmiUntag,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_smi_untag(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checked_uint32_to_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckedUint32ToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checked_uint32_to_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_checkpointed_jump(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CheckpointedJump,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_checkpointed_jump(value, seed)
    }

    #[inline]
    pub unsafe fn hash_cons_string_map(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ConsStringMap,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_cons_string_map(value, seed)
    }

    #[inline]
    pub unsafe fn hash_constant_gap_move(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ConstantGapMove,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_constant_gap_move(value, seed)
    }

    #[inline]
    pub unsafe fn hash_construct(self, hasher: HashEqHash<*mut NodeBase>, value: *mut Construct, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_construct(value, seed)
    }

    #[inline]
    pub unsafe fn hash_construct_forward_varargs(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ConstructForwardVarargs,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_construct_forward_varargs(value, seed)
    }

    #[inline]
    pub unsafe fn hash_construct_with_spread(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ConstructWithSpread,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_construct_with_spread(value, seed)
    }

    #[inline]
    pub unsafe fn hash_convert_hole_to_undefined(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ConvertHoleToUndefined,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_convert_hole_to_undefined(value, seed)
    }

    #[inline]
    pub unsafe fn hash_convert_receiver(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ConvertReceiver,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_convert_receiver(value, seed)
    }

    #[inline]
    pub unsafe fn hash_create_array_literal(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CreateArrayLiteral,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_create_array_literal(value, seed)
    }

    #[inline]
    pub unsafe fn hash_create_closure(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CreateClosure,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_create_closure(value, seed)
    }

    #[inline]
    pub unsafe fn hash_create_fast_array_elements(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CreateFastArrayElements,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_create_fast_array_elements(value, seed)
    }

    #[inline]
    pub unsafe fn hash_create_function_context(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CreateFunctionContext,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_create_function_context(value, seed)
    }

    #[inline]
    pub unsafe fn hash_create_object_literal(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CreateObjectLiteral,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_create_object_literal(value, seed)
    }

    #[inline]
    pub unsafe fn hash_create_regexp_literal(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CreateRegExpLiteral,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_create_regexp_literal(value, seed)
    }

    #[inline]
    pub unsafe fn hash_create_shallow_array_literal(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CreateShallowArrayLiteral,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_create_shallow_array_literal(value, seed)
    }

    #[inline]
    pub unsafe fn hash_create_shallow_object_literal(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut CreateShallowObjectLiteral,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_create_shallow_object_literal(value, seed)
    }

    #[inline]
    pub unsafe fn hash_dead(self, hasher: HashEqHash<*mut NodeBase>, value: *mut Dead, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_dead(value, seed)
    }

    #[inline]
    pub unsafe fn hash_dead_value(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut DeadValue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_dead_value(value, seed)
    }

    #[inline]
    pub unsafe fn hash_debug_break(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut DebugBreak,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_debug_break(value, seed)
    }

    #[inline]
    pub unsafe fn hash_define_keyed_own_generic(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut DefineKeyedOwnGeneric,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_define_keyed_own_generic(value, seed)
    }

    #[inline]
    pub unsafe fn hash_define_named_own_generic(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut DefineNamedOwnGeneric,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_define_named_own_generic(value, seed)
    }

    #[inline]
    pub unsafe fn hash_delete_property(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut DeleteProperty,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_delete_property(value, seed)
    }

    #[inline]
    pub unsafe fn hash_deopt(self, hasher: HashEqHash<*mut NodeBase>, value: *mut Deopt, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_deopt(value, seed)
    }

    #[inline]
    pub unsafe fn hash_ensure_writable_fast_elements(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut EnsureWritableFastElements,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_ensure_writable_fast_elements(value, seed)
    }

    #[inline]
    pub unsafe fn hash_extend_properties_backing_store(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ExtendPropertiesBackingStore,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_extend_properties_backing_store(value, seed)
    }

    #[inline]
    pub unsafe fn hash_fast_create_closure(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut FastCreateClosure,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_fast_create_closure(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_abs(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64Abs,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_abs(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_add(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64Add,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_add(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_compare(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64Compare,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_compare(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_constant(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64Constant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_constant(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_count_leading_zeros(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64CountLeadingZeros,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_count_leading_zeros(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_divide(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64Divide,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_divide(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_exponentiate(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64Exponentiate,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_exponentiate(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_ieee754_binary(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64Ieee754Binary,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_ieee754_binary(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_ieee754_unary(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64Ieee754Unary,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_ieee754_unary(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_max(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64Max,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_max(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_min(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64Min,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_min(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_modulus(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64Modulus,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_modulus(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_multiply(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64Multiply,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_multiply(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_negate(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64Negate,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_negate(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_round(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64Round,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_round(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_round_to_float32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64RoundToFloat32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_round_to_float32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_same_value(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64SameValue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_same_value(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_speculate_safe_add(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64SpeculateSafeAdd,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_speculate_safe_add(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_sqrt(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64Sqrt,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_sqrt(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_subtract(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64Subtract,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_subtract(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_to_boolean(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64ToBoolean,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_to_boolean(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_to_silenced_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64ToSilencedFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_to_silenced_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_to_string(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64ToString,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_to_string(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_to_tagged(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64ToTagged,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_to_tagged(value, seed)
    }

    #[inline]
    pub unsafe fn hash_float64_to_uint8_clamped(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Float64ToUint8Clamped,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_float64_to_uint8_clamped(value, seed)
    }

    #[inline]
    pub unsafe fn hash_for_in_next(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ForInNext,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_for_in_next(value, seed)
    }

    #[inline]
    pub unsafe fn hash_for_in_prepare(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ForInPrepare,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_for_in_prepare(value, seed)
    }

    #[inline]
    pub unsafe fn hash_fulfill_promise(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut FulfillPromise,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_fulfill_promise(value, seed)
    }

    #[inline]
    pub unsafe fn hash_function_entry_stack_check(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut FunctionEntryStackCheck,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_function_entry_stack_check(value, seed)
    }

    #[inline]
    pub unsafe fn hash_gap_move(self, hasher: HashEqHash<*mut NodeBase>, value: *mut GapMove, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_gap_move(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generator_restore_register(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GeneratorRestoreRegister,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generator_restore_register(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generator_store(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GeneratorStore,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generator_store(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_add(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericAdd,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_add(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_bitwise_and(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericBitwiseAnd,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_bitwise_and(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_bitwise_not(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericBitwiseNot,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_bitwise_not(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_bitwise_or(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericBitwiseOr,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_bitwise_or(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_bitwise_xor(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericBitwiseXor,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_bitwise_xor(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_decrement(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericDecrement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_decrement(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_divide(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericDivide,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_divide(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_equal(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericEqual,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_equal(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_exponentiate(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericExponentiate,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_exponentiate(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_greater_than(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericGreaterThan,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_greater_than(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_greater_than_or_equal(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericGreaterThanOrEqual,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_greater_than_or_equal(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_increment(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericIncrement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_increment(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_less_than(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericLessThan,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_less_than(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_less_than_or_equal(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericLessThanOrEqual,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_less_than_or_equal(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_modulus(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericModulus,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_modulus(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_multiply(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericMultiply,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_multiply(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_negate(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericNegate,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_negate(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_shift_left(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericShiftLeft,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_shift_left(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_shift_right(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericShiftRight,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_shift_right(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_shift_right_logical(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericShiftRightLogical,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_shift_right_logical(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_strict_equal(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericStrictEqual,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_strict_equal(value, seed)
    }

    #[inline]
    pub unsafe fn hash_generic_subtract(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GenericSubtract,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_generic_subtract(value, seed)
    }

    #[inline]
    pub unsafe fn hash_get_continuation_preserved_embedder_data(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GetContinuationPreservedEmbedderData,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_get_continuation_preserved_embedder_data(value, seed)
    }

    #[inline]
    pub unsafe fn hash_get_iterator(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GetIterator,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_get_iterator(value, seed)
    }

    #[inline]
    pub unsafe fn hash_get_keyed_generic(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GetKeyedGeneric,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_get_keyed_generic(value, seed)
    }

    #[inline]
    pub unsafe fn hash_get_second_returned_value(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GetSecondReturnedValue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_get_second_returned_value(value, seed)
    }

    #[inline]
    pub unsafe fn hash_get_template_object(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut GetTemplateObject,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_get_template_object(value, seed)
    }

    #[inline]
    pub unsafe fn hash_handle_no_heap_writes_interrupt(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut HandleNoHeapWritesInterrupt,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_handle_no_heap_writes_interrupt(value, seed)
    }

    #[inline]
    pub unsafe fn hash_has_in_prototype_chain(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut HasInPrototypeChain,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_has_in_prototype_chain(value, seed)
    }

    #[inline]
    pub unsafe fn hash_heap_constant(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut HeapConstant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_heap_constant(value, seed)
    }

    #[inline]
    pub unsafe fn hash_holey_float64_constant(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut HoleyFloat64Constant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_holey_float64_constant(value, seed)
    }

    #[inline]
    pub unsafe fn hash_holey_float64_is_undefined_or_hole(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut HoleyFloat64IsUndefinedOrHole,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_holey_float64_is_undefined_or_hole(value, seed)
    }

    #[inline]
    pub unsafe fn hash_holey_float64_to_tagged(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut HoleyFloat64ToTagged,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_holey_float64_to_tagged(value, seed)
    }

    #[inline]
    pub unsafe fn hash_identity(self, hasher: HashEqHash<*mut NodeBase>, value: *mut Identity, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_identity(value, seed)
    }

    #[inline]
    pub unsafe fn hash_initial_value(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut InitialValue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_initial_value(value, seed)
    }

    #[inline]
    pub unsafe fn hash_inlined_allocation(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut InlinedAllocation,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_inlined_allocation(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_abs_with_overflow(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32AbsWithOverflow,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_abs_with_overflow(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_add(self, hasher: HashEqHash<*mut NodeBase>, value: *mut Int32Add, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_add(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_add_with_overflow(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32AddWithOverflow,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_add_with_overflow(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_bitwise_and(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32BitwiseAnd,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_bitwise_and(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_bitwise_not(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32BitwiseNot,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_bitwise_not(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_bitwise_or(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32BitwiseOr,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_bitwise_or(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_bitwise_xor(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32BitwiseXor,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_bitwise_xor(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_compare(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32Compare,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_compare(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_constant(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32Constant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_constant(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_count_leading_zeros(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32CountLeadingZeros,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_count_leading_zeros(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_decrement(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32Decrement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_decrement(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_decrement_with_overflow(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32DecrementWithOverflow,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_decrement_with_overflow(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_divide(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32Divide,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_divide(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_divide_with_overflow(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32DivideWithOverflow,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_divide_with_overflow(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_increment(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32Increment,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_increment(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_increment_with_overflow(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32IncrementWithOverflow,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_increment_with_overflow(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_modulus_with_overflow(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32ModulusWithOverflow,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_modulus_with_overflow(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_multiply(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32Multiply,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_multiply(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_multiply_overflown_bits(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32MultiplyOverflownBits,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_multiply_overflown_bits(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_multiply_with_overflow(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32MultiplyWithOverflow,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_multiply_with_overflow(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_negate_with_overflow(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32NegateWithOverflow,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_negate_with_overflow(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_shift_left(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32ShiftLeft,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_shift_left(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_shift_right(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32ShiftRight,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_shift_right(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_shift_right_logical(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32ShiftRightLogical,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_shift_right_logical(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_subtract(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32Subtract,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_subtract(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_subtract_with_overflow(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32SubtractWithOverflow,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_subtract_with_overflow(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_to_boolean(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32ToBoolean,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_to_boolean(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_to_number(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32ToNumber,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_to_number(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_to_string(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32ToString,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_to_string(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int32_to_uint8_clamped(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Int32ToUint8Clamped,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int32_to_uint8_clamped(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int_ptr_constant(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut IntPtrConstant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int_ptr_constant(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int_ptr_to_boolean(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut IntPtrToBoolean,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int_ptr_to_boolean(value, seed)
    }

    #[inline]
    pub unsafe fn hash_int_ptr_to_number(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut IntPtrToNumber,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_int_ptr_to_number(value, seed)
    }

    #[inline]
    pub unsafe fn hash_jump(self, hasher: HashEqHash<*mut NodeBase>, value: *mut Jump, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_jump(value, seed)
    }

    #[inline]
    pub unsafe fn hash_jump_loop(self, hasher: HashEqHash<*mut NodeBase>, value: *mut JumpLoop, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_jump_loop(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_context_slot(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadContextSlot,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_context_slot(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_context_slot_no_cells(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadContextSlotNoCells,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_context_slot_no_cells(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_data_view_byte_length(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadDataViewByteLength,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_data_view_byte_length(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_data_view_data_pointer(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadDataViewDataPointer,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_data_view_data_pointer(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_dictionary_field(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadDictionaryField,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_dictionary_field(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_double_constant_typed_array_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadDoubleConstantTypedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_double_constant_typed_array_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_double_data_view_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadDoubleDataViewElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_double_data_view_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_double_typed_array_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadDoubleTypedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_double_typed_array_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_enum_cache_length(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadEnumCacheLength,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_enum_cache_length(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_fixed_array_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadFixedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_fixed_array_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_fixed_double_array_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadFixedDoubleArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_fixed_double_array_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_global(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadGlobal,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_global(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_holey_fixed_double_array_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadHoleyFixedDoubleArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_holey_fixed_double_array_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_int32_data_view_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadInt32DataViewElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_int32_data_view_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_named_from_super_generic(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadNamedFromSuperGeneric,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_named_from_super_generic(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_named_generic(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadNamedGeneric,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_named_generic(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_signed_int_constant_typed_array_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadSignedIntConstantTypedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_signed_int_constant_typed_array_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_signed_int_typed_array_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadSignedIntTypedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_signed_int_typed_array_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_tagged_field(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadTaggedField,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_tagged_field(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_tagged_field_by_field_index(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadTaggedFieldByFieldIndex,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_tagged_field_by_field_index(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_typed_array_length(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadTypedArrayLength,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_typed_array_length(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_uint32_data_view_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadUint32DataViewElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_uint32_data_view_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_unsigned_int_constant_typed_array_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadUnsignedIntConstantTypedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_unsigned_int_constant_typed_array_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_load_unsigned_int_typed_array_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LoadUnsignedIntTypedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_load_unsigned_int_typed_array_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_logical_not(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut LogicalNot,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_logical_not(value, seed)
    }

    #[inline]
    pub unsafe fn hash_major_gc_for_compiler_testing(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut MajorGCForCompilerTesting,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_major_gc_for_compiler_testing(value, seed)
    }

    #[inline]
    pub unsafe fn hash_map_prototype_get(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut MapPrototypeGet,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_map_prototype_get(value, seed)
    }

    #[inline]
    pub unsafe fn hash_map_prototype_get_int32_key(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut MapPrototypeGetInt32Key,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_map_prototype_get_int32_key(value, seed)
    }

    #[inline]
    pub unsafe fn hash_maybe_grow_fast_elements(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut MaybeGrowFastElements,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_maybe_grow_fast_elements(value, seed)
    }

    #[inline]
    pub unsafe fn hash_migrate_map_if_needed(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut MigrateMapIfNeeded,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_migrate_map_if_needed(value, seed)
    }

    #[inline]
    pub unsafe fn hash_new_cons_string(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut NewConsString,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_new_cons_string(value, seed)
    }

    #[inline]
    pub unsafe fn hash_number_to_string(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut NumberToString,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_number_to_string(value, seed)
    }

    #[inline]
    pub unsafe fn hash_object_is_array(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ObjectIsArray,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_object_is_array(value, seed)
    }

    #[inline]
    pub unsafe fn hash_phi(self, hasher: HashEqHash<*mut NodeBase>, value: *mut Phi, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_phi(value, seed)
    }

    #[inline]
    pub unsafe fn hash_process_wasm_argument(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ProcessWasmArgument,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_process_wasm_argument(value, seed)
    }

    #[inline]
    pub unsafe fn hash_reduce_interrupt_budget_for_loop(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ReduceInterruptBudgetForLoop,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_reduce_interrupt_budget_for_loop(value, seed)
    }

    #[inline]
    pub unsafe fn hash_reduce_interrupt_budget_for_return(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ReduceInterruptBudgetForReturn,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_reduce_interrupt_budget_for_return(value, seed)
    }

    #[inline]
    pub unsafe fn hash_register_input(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut RegisterInput,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_register_input(value, seed)
    }

    #[inline]
    pub unsafe fn hash_rest_length(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut RestLength,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_rest_length(value, seed)
    }

    #[inline]
    pub unsafe fn hash_retain(self, hasher: HashEqHash<*mut NodeBase>, value: *mut Retain, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_retain(value, seed)
    }

    #[inline]
    pub unsafe fn hash_return(self, hasher: HashEqHash<*mut NodeBase>, value: *mut Return, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_return(value, seed)
    }

    #[inline]
    pub unsafe fn hash_returned_value(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ReturnedValue,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_returned_value(value, seed)
    }

    #[inline]
    pub unsafe fn hash_root_constant(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut RootConstant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_root_constant(value, seed)
    }

    #[inline]
    pub unsafe fn hash_set_continuation_preserved_embedder_data(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut SetContinuationPreservedEmbedderData,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_set_continuation_preserved_embedder_data(value, seed)
    }

    #[inline]
    pub unsafe fn hash_set_keyed_generic(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut SetKeyedGeneric,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_set_keyed_generic(value, seed)
    }

    #[inline]
    pub unsafe fn hash_set_named_generic(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut SetNamedGeneric,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_set_named_generic(value, seed)
    }

    #[inline]
    pub unsafe fn hash_set_pending_message(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut SetPendingMessage,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_set_pending_message(value, seed)
    }

    #[inline]
    pub unsafe fn hash_set_prototype_has(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut SetPrototypeHas,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_set_prototype_has(value, seed)
    }

    #[inline]
    pub unsafe fn hash_smi_constant(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut SmiConstant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_smi_constant(value, seed)
    }

    #[inline]
    pub unsafe fn hash_smi_to_string(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut SmiToString,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_smi_to_string(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_context_slot_with_write_barrier(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreContextSlotWithWriteBarrier,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_context_slot_with_write_barrier(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_double_constant_typed_array_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreDoubleConstantTypedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_double_constant_typed_array_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_double_data_view_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreDoubleDataViewElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_double_data_view_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_double_typed_array_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreDoubleTypedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_double_typed_array_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_fixed_array_element_no_write_barrier(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreFixedArrayElementNoWriteBarrier,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_fixed_array_element_no_write_barrier(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_fixed_array_element_with_write_barrier(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreFixedArrayElementWithWriteBarrier,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_fixed_array_element_with_write_barrier(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_fixed_double_array_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreFixedDoubleArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_fixed_double_array_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_fixed_double_array_hole(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreFixedDoubleArrayHole,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_fixed_double_array_hole(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_fixed_holey_double_array_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreFixedHoleyDoubleArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_fixed_holey_double_array_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_float64_context_cell(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreFloat64ContextCell,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_float64_context_cell(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_global(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreGlobal,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_global(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_in_array_literal_generic(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreInArrayLiteralGeneric,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_in_array_literal_generic(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_int32_context_cell(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreInt32ContextCell,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_int32_context_cell(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_int32_data_view_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreInt32DataViewElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_int32_data_view_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_int_constant_typed_array_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreIntConstantTypedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_int_constant_typed_array_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_int_typed_array_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreIntTypedArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_int_typed_array_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_map(self, hasher: HashEqHash<*mut NodeBase>, value: *mut StoreMap, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_map(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_smi_context_cell(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreSmiContextCell,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_smi_context_cell(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_tagged_field_no_write_barrier(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreTaggedFieldNoWriteBarrier,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_tagged_field_no_write_barrier(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_tagged_field_with_write_barrier(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreTaggedFieldWithWriteBarrier,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_tagged_field_with_write_barrier(value, seed)
    }

    #[inline]
    pub unsafe fn hash_store_trusted_pointer_field_with_write_barrier(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StoreTrustedPointerFieldWithWriteBarrier,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_store_trusted_pointer_field_with_write_barrier(value, seed)
    }

    #[inline]
    pub unsafe fn hash_string_at(self, hasher: HashEqHash<*mut NodeBase>, value: *mut StringAt, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_string_at(value, seed)
    }

    #[inline]
    pub unsafe fn hash_string_concat(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StringConcat,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_string_concat(value, seed)
    }

    #[inline]
    pub unsafe fn hash_string_equal(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StringEqual,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_string_equal(value, seed)
    }

    #[inline]
    pub unsafe fn hash_string_index_of(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StringIndexOf,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_string_index_of(value, seed)
    }

    #[inline]
    pub unsafe fn hash_string_length(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StringLength,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_string_length(value, seed)
    }

    #[inline]
    pub unsafe fn hash_string_locale_compare_intl(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StringLocaleCompareIntl,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_string_locale_compare_intl(value, seed)
    }

    #[inline]
    pub unsafe fn hash_string_slice(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StringSlice,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_string_slice(value, seed)
    }

    #[inline]
    pub unsafe fn hash_string_substring(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut StringSubstring,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_string_substring(value, seed)
    }

    #[inline]
    pub unsafe fn hash_switch(self, hasher: HashEqHash<*mut NodeBase>, value: *mut Switch, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_switch(value, seed)
    }

    #[inline]
    pub unsafe fn hash_tagged_count_leading_zeros(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TaggedCountLeadingZeros,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_tagged_count_leading_zeros(value, seed)
    }

    #[inline]
    pub unsafe fn hash_tagged_equal(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TaggedEqual,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_tagged_equal(value, seed)
    }

    #[inline]
    pub unsafe fn hash_tagged_index_constant(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TaggedIndexConstant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_tagged_index_constant(value, seed)
    }

    #[inline]
    pub unsafe fn hash_tagged_not_equal(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TaggedNotEqual,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_tagged_not_equal(value, seed)
    }

    #[inline]
    pub unsafe fn hash_test_instance_of(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TestInstanceOf,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_test_instance_of(value, seed)
    }

    #[inline]
    pub unsafe fn hash_test_type_of(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TestTypeOf,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_test_type_of(value, seed)
    }

    #[inline]
    pub unsafe fn hash_test_undetectable(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TestUndetectable,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_test_undetectable(value, seed)
    }

    #[inline]
    pub unsafe fn hash_throw(self, hasher: HashEqHash<*mut NodeBase>, value: *mut Throw, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_throw(value, seed)
    }

    #[inline]
    pub unsafe fn hash_throw_if_not_callable(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ThrowIfNotCallable,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_throw_if_not_callable(value, seed)
    }

    #[inline]
    pub unsafe fn hash_throw_if_not_super_constructor(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ThrowIfNotSuperConstructor,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_throw_if_not_super_constructor(value, seed)
    }

    #[inline]
    pub unsafe fn hash_throw_reference_error_if_tdz_hole(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ThrowReferenceErrorIfTdzHole,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_throw_reference_error_if_tdz_hole(value, seed)
    }

    #[inline]
    pub unsafe fn hash_throw_super_already_called_if_not_tdz_hole(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_throw_super_already_called_if_not_tdz_hole(value, seed)
    }

    #[inline]
    pub unsafe fn hash_throw_super_not_called_if_tdz_hole(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ThrowSuperNotCalledIfTdzHole,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_throw_super_not_called_if_tdz_hole(value, seed)
    }

    #[inline]
    pub unsafe fn hash_to_boolean(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ToBoolean,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_to_boolean(value, seed)
    }

    #[inline]
    pub unsafe fn hash_to_boolean_logical_not(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ToBooleanLogicalNot,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_to_boolean_logical_not(value, seed)
    }

    #[inline]
    pub unsafe fn hash_to_name(self, hasher: HashEqHash<*mut NodeBase>, value: *mut ToName, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_to_name(value, seed)
    }

    #[inline]
    pub unsafe fn hash_to_number_or_numeric(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut ToNumberOrNumeric,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_to_number_or_numeric(value, seed)
    }

    #[inline]
    pub unsafe fn hash_to_object(self, hasher: HashEqHash<*mut NodeBase>, value: *mut ToObject, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_to_object(value, seed)
    }

    #[inline]
    pub unsafe fn hash_to_string(self, hasher: HashEqHash<*mut NodeBase>, value: *mut ToString, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_to_string(value, seed)
    }

    #[inline]
    pub unsafe fn hash_transition_and_store_array_element(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TransitionAndStoreArrayElement,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_transition_and_store_array_element(value, seed)
    }

    #[inline]
    pub unsafe fn hash_transition_elements_kind(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TransitionElementsKind,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_transition_elements_kind(value, seed)
    }

    #[inline]
    pub unsafe fn hash_transition_elements_kind_or_check_map(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TransitionElementsKindOrCheckMap,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_transition_elements_kind_or_check_map(value, seed)
    }

    #[inline]
    pub unsafe fn hash_trap(self, hasher: HashEqHash<*mut NodeBase>, value: *mut Trap, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_trap(value, seed)
    }

    #[inline]
    pub unsafe fn hash_truncate_checked_number_as_safe_int_to_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TruncateCheckedNumberAsSafeIntToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_truncate_checked_number_as_safe_int_to_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_truncate_checked_number_or_oddball_to_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TruncateCheckedNumberOrOddballToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_truncate_checked_number_or_oddball_to_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_truncate_float64_as_safe_int_to_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TruncateFloat64AsSafeIntToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_truncate_float64_as_safe_int_to_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_truncate_float64_to_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TruncateFloat64ToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_truncate_float64_to_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_truncate_holey_float64_as_safe_int_to_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TruncateHoleyFloat64AsSafeIntToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_truncate_holey_float64_as_safe_int_to_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_truncate_holey_float64_to_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TruncateHoleyFloat64ToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_truncate_holey_float64_to_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_truncate_uint32_to_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TruncateUint32ToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_truncate_uint32_to_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_truncate_unsafe_number_as_safe_int_to_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TruncateUnsafeNumberAsSafeIntToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_truncate_unsafe_number_as_safe_int_to_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_truncate_unsafe_number_or_oddball_to_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TruncateUnsafeNumberOrOddballToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_truncate_unsafe_number_or_oddball_to_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_trusted_constant(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TrustedConstant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_trusted_constant(value, seed)
    }

    #[inline]
    pub unsafe fn hash_turbofan_static_assert(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut TurbofanStaticAssert,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_turbofan_static_assert(value, seed)
    }

    #[inline]
    pub unsafe fn hash_uint32_constant(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Uint32Constant,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_uint32_constant(value, seed)
    }

    #[inline]
    pub unsafe fn hash_uint32_to_number(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Uint32ToNumber,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_uint32_to_number(value, seed)
    }

    #[inline]
    pub unsafe fn hash_uint32_to_uint8_clamped(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut Uint32ToUint8Clamped,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_uint32_to_uint8_clamped(value, seed)
    }

    #[inline]
    pub unsafe fn hash_unsafe_float64_to_holey_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut UnsafeFloat64ToHoleyFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_unsafe_float64_to_holey_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_unsafe_float64_to_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut UnsafeFloat64ToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_unsafe_float64_to_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_unsafe_holey_float64_to_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut UnsafeHoleyFloat64ToFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_unsafe_holey_float64_to_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_unsafe_holey_float64_to_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut UnsafeHoleyFloat64ToInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_unsafe_holey_float64_to_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_unsafe_int32_to_uint32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut UnsafeInt32ToUint32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_unsafe_int32_to_uint32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_unsafe_number_or_oddball_to_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut UnsafeNumberOrOddballToFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_unsafe_number_or_oddball_to_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_unsafe_number_or_oddball_to_holey_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut UnsafeNumberOrOddballToHoleyFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_unsafe_number_or_oddball_to_holey_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_unsafe_number_to_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut UnsafeNumberToFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_unsafe_number_to_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_unsafe_smi_tag_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut UnsafeSmiTagFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_unsafe_smi_tag_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_unsafe_smi_tag_holey_float64(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut UnsafeSmiTagHoleyFloat64,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_unsafe_smi_tag_holey_float64(value, seed)
    }

    #[inline]
    pub unsafe fn hash_unsafe_smi_tag_int32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut UnsafeSmiTagInt32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_unsafe_smi_tag_int32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_unsafe_smi_tag_int_ptr(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut UnsafeSmiTagIntPtr,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_unsafe_smi_tag_int_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_unsafe_smi_tag_uint32(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut UnsafeSmiTagUint32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_unsafe_smi_tag_uint32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_unsafe_smi_untag(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut UnsafeSmiUntag,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_unsafe_smi_untag(value, seed)
    }

    #[inline]
    pub unsafe fn hash_unwrap_string_wrapper(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut UnwrapStringWrapper,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_unwrap_string_wrapper(value, seed)
    }

    #[inline]
    pub unsafe fn hash_update_js_array_length(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut UpdateJSArrayLength,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_update_js_array_length(value, seed)
    }

    #[inline]
    pub unsafe fn hash_weak_map_prototype_get(
        self,
        hasher: HashEqHash<*mut NodeBase>,
        value: *mut WeakMapPrototypeGet,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_weak_map_prototype_get(value, seed)
    }

    #[inline]
    pub unsafe fn hash_str(self, hasher: StringHash, value: *const i8, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed(basic_string_view::<i8, CharTraitsI8>::from_s(value), seed)
    }

    #[inline]
    pub unsafe fn hash_string(self, hasher: StringHash, value: *const basic_string<i8>, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed(<basic_string<i8>>::to_string_view(value), seed)
    }

    #[inline]
    pub unsafe fn hash_string_view(
        self,
        hasher: StringHash,
        value: basic_string_view<i8, CharTraitsI8>,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed(value, seed)
    }

    #[inline]
    pub unsafe fn hash_i32_i32(self, hasher: Hash<i32>, value: i32, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<i32> { _empty: 0, _of: std::marker::PhantomData }.hash_with_seed_i32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_u32(self, hasher: Hash<u32>, value: u32, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<u32> { _empty: 0, _of: std::marker::PhantomData }.hash_with_seed_u32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_usize(self, hasher: Hash<usize>, value: usize, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<usize> { _empty: 0, _of: std::marker::PhantomData }.hash_with_seed_usize(value, seed)
    }
}

/// Convenience function that combines `hash_state` with the byte representation
/// of `value`.
pub unsafe fn hash_bytes_u8(hash_state: MixingHashState, value: *const u8) -> MixingHashState {
    let start = value;
    let v = *start as usize;
    rt::zeroed!(CombineRaw).call(hash_state, v)
}

pub unsafe fn hash_bytes_memory_representation_enum(
    hash_state: MixingHashState,
    value: *const MemoryRepresentationEnum,
) -> MixingHashState {
    let start = value as *const u8;
    let v = *start as usize;
    rt::zeroed!(CombineRaw).call(hash_state, v)
}

/// AbslHashValue() for hashing pointers
pub unsafe fn absl_hash_value(hash_state: MixingHashState, ptr: *mut InlinedAllocation) -> MixingHashState {
    let v = ptr as usize;
    // Due to alignment, pointers tend to have low bits as zero, and the next few
    // bits follow a pattern since they are also multiples of some base value.
    // The PointerAlignment test verifies that our mixing is good enough to handle
    // these cases.
    HashStateBase::combine_with_value_usize(hash_state, &raw const v)
}

// -----------------------------------------------------------------------------
// AbslHashValue for Composite Types
// -----------------------------------------------------------------------------

/// AbslHashValue() for hashing pairs
pub unsafe fn absl_hash_value_op_index(hash_state: MixingHashState, p: *const pair<OpIndex, i32>) -> MixingHashState {
    HashStateBase::combine_with_value_op_index_i32(hash_state, (*p).first, &raw const (*p).second)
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
pub unsafe fn absl_hash_value_string_view(
    hash_state: MixingHashState,
    str_: basic_string_view<i8, CharTraitsI8>,
) -> MixingHashState {
    HashStateBase::combine_contiguous_i8(hash_state, str_.data(), str_.size())
}

// -----------------------------------------------------------------------------

/// Mixes all values in the range [data, data+size) into the hash state.
/// This overload accepts only uniquely-represented types, and hashes them by
/// hashing the entire range of bytes.
pub unsafe fn hash_range_or_bytes(hash_state: MixingHashState, data: *const i8, size: usize) -> MixingHashState {
    let bytes = data as *const u8;
    MixingHashState::combine_contiguous(hash_state, bytes, size_of::<i8>() * size)
}

impl UniquelyRepresentedProbe {
    #[inline]
    pub unsafe fn invoke_u8(state: MixingHashState, value: *const u8) -> MixingHashState { hash_bytes_u8(state, value) }

    #[inline]
    pub unsafe fn invoke_memory_representation_enum(
        state: MixingHashState,
        value: *const MemoryRepresentationEnum,
    ) -> MixingHashState {
        hash_bytes_memory_representation_enum(state, value)
    }
}

impl HashSelectHashValueProbeOpIndex {
    /// The std::conditional_t<false, H, T> test is to enable SFINAE by making T
    /// be a dependent type.
    #[inline]
    pub unsafe fn invoke_op_index(state: MixingHashState, value: pair<OpIndex, i32>) -> MixingHashState {
        absl_hash_value_op_index(state, &raw const value)
    }
}

impl MixingHashState {
    /// For performance reasons in non-opt mode, we specialize this for
    /// integral types.
    /// Otherwise we would be instantiating and calling dozens of functions for
    /// something that is just one multiplication and a couple xor's.
    /// The result should be the same as running the whole algorithm, but faster.
    #[inline]
    pub unsafe fn hash_with_seed_u32(value: u32, seed: usize) -> usize {
        // Special case for `bool`, which `make_unsigned` does not support.
        combine_raw_impl(seed, value as usize)
    }

    #[inline]
    pub unsafe fn hash_with_seed_usize(value: usize, seed: usize) -> usize {
        // Special case for `bool`, which `make_unsigned` does not support.
        combine_raw_impl(seed, value)
    }

    #[inline]
    pub unsafe fn hash_with_seed_op_index(value: pair<OpIndex, i32>, seed: usize) -> usize {
        HashStateBase::combine_with_value_op_index_pair(Self::new(seed), value).state
    }
}

impl HashImpl<i32> {
    #[inline]
    pub unsafe fn hash_with_seed_i32(self, value: i32, seed: usize) -> usize {
        MixingHashState::hash_with_seed_i32(value, seed)
    }
}

impl HashImpl<u32> {
    #[inline]
    pub unsafe fn hash_with_seed_u32(self, value: u32, seed: usize) -> usize {
        MixingHashState::hash_with_seed_u32(value, seed)
    }
}

impl HashImpl<usize> {
    #[inline]
    pub unsafe fn hash_with_seed_usize(self, value: usize, seed: usize) -> usize {
        MixingHashState::hash_with_seed_usize(value, seed)
    }
}

impl Hash<OpIndex> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

impl HashStateBase {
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
    pub unsafe fn combine_with_value_i32_u8(
        state: MixingHashState,
        value: *const i32,
        values: *const u8,
        values_4: *const MemoryRepresentationEnum,
    ) -> MixingHashState {
        Self::combine_with_value_u8(UniquelyRepresentedProbe::invoke::<i32>(state, value), values, values_4)
    }

    pub unsafe fn combine_with_value_op_index_pair(
        state: MixingHashState,
        value: pair<OpIndex, i32>,
    ) -> MixingHashState {
        Self::combine(HashSelectHashValueProbeOpIndex::invoke_op_index(state, value))
    }

    pub unsafe fn combine_with_value_u8(
        state: MixingHashState,
        value: *const u8,
        values: *const MemoryRepresentationEnum,
    ) -> MixingHashState {
        Self::combine_with_value_memory_representation_enum(UniquelyRepresentedProbe::invoke_u8(state, value), values)
    }

    pub unsafe fn combine_with_value_memory_representation_enum(
        state: MixingHashState,
        value: *const MemoryRepresentationEnum,
    ) -> MixingHashState {
        Self::combine(UniquelyRepresentedProbe::invoke_memory_representation_enum(state, value))
    }

    pub unsafe fn combine_with_value_op_index_i32(
        state: MixingHashState,
        value: OpIndex,
        values: *const i32,
    ) -> MixingHashState {
        Self::combine_with_value::<i32>(HashSelectHashValueProbe::<OpIndex>::invoke(state, value), values)
    }

    pub unsafe fn combine_with_value_op_index_optional_op_index(
        state: MixingHashState,
        value: OpIndex,
        values: OptionalOpIndex,
        values_4: *const i32,
        values_5: *const u8,
        values_6: *const MemoryRepresentationEnum,
    ) -> MixingHashState {
        Self::combine_with_value_optional_op_index(
            HashSelectHashValueProbe::<OpIndex>::invoke(state, value),
            values,
            values_4,
            values_5,
            values_6,
        )
    }

    pub unsafe fn combine_with_value_optional_op_index(
        state: MixingHashState,
        value: OptionalOpIndex,
        values: *const i32,
        values_4: *const u8,
        values_5: *const MemoryRepresentationEnum,
    ) -> MixingHashState {
        Self::combine_with_value_i32_u8(
            HashSelectHashValueProbe::<OptionalOpIndex>::invoke(state, value),
            values,
            values_4,
            values_5,
        )
    }

    pub unsafe fn combine_with_value_inlined_allocation(
        state: MixingHashState,
        value: *mut InlinedAllocation,
        values: *const i32,
    ) -> MixingHashState {
        Self::combine_with_value::<i32>(
            HashSelectHashValueProbe::<*mut InlinedAllocation>::invoke_mixing_hash_state_2::<
                MixingHashState,
                *mut InlinedAllocation,
            >(state, value),
            values,
        )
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
        hash_range_or_bytes(state, data, size)
    }
}
