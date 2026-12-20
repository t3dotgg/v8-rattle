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
// Define the default Hash and Eq functions for SwissTable containers.
//
// std::hash<T> and std::equal_to<T> are not appropriate hash and equal
// functions for SwissTable containers. There are two reasons for this.
//
// SwissTable containers are power of 2 sized containers:
//
// This means they use the lower bits of the hash value to find the slot for
// each entry. The typical hash function for integral types is the identity.
// This is a very weak hash function for SwissTable and any power of 2 sized
// hashtable implementation which will lead to excessive collisions. For
// SwissTable we use murmur3 style mixing to reduce collisions to a minimum.
//
// SwissTable containers support heterogeneous lookup:
//
// In order to make heterogeneous lookup work, hash and equal functions must be
// polymorphic. At the same time they have to satisfy the same requirements the
// C++ standard imposes on hash functions and equality operators. That is:
//
//   if hash_default_eq<T>(a, b) returns true for any a and b of type T, then
//   hash_default_hash<T>(a) must equal hash_default_hash<T>(b)
//
// For SwissTable containers this requirement is relaxed to allow a and b of
// any and possibly different types. Note that like the standard the hash and
// equal functions are still bound to T. This is important because some type U
// can be hashed by/tested for equality differently depending on T. A notable
// example is `const char*`. `const char*` is treated as a c-style string when
// the hash function is hash<std::string> but as a pointer when the hash
// function is hash<void*>.
//
// From third_party/abseil-cpp/absl/container/internal/hash_function_defaults.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::{basic_string_view, eq};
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
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashStringView, HashWithSeed};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringHash {
    pub _empty: u8,
}

impl StringHash {
    #[inline]
    pub unsafe fn hash_with_seed(self, v: basic_string_view<i8, CharTraitsI8>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_2::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
            HashStringView { _empty: 0, _of: std::marker::PhantomData },
            v,
            seed,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringEq {
    pub _empty: u8,
}

impl StringEq {
    #[inline]
    pub unsafe fn call(
        self,
        lhs: basic_string_view<i8, CharTraitsI8>,
        rhs: basic_string_view<i8, CharTraitsI8>,
    ) -> bool {
        eq(lhs, rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEqHash<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> HashEqHash<*const T> {
    #[inline]
    pub unsafe fn hash_with_seed_ptr(self, ptr: *const T, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const T, *const T>(
            Hash::<*const T> { _empty: 0, _of: std::marker::PhantomData },
            ptr,
            seed,
        )
    }
}

impl<T: Copy> HashEqHash<T> {
    #[inline]
    pub unsafe fn hash_with_seed<U: Copy>(self, ptr: *mut U, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const U, *const U>(
            Hash::<*const U> { _empty: 0, _of: std::marker::PhantomData },
            ptr,
            seed,
        )
    }
}

impl HashEqHash<*mut Isolate> {
    #[inline]
    pub unsafe fn hash_with_seed_mutrtcvoid(self, ptr: *const *mut rt::c_void, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const Isolate, *const Isolate>(
            Hash::<*const Isolate> { _empty: 0, _of: std::marker::PhantomData },
            std::ptr::null::<Isolate>(),
            seed,
        )
    }
}

impl HashEqHash<*mut NodeBase> {
    #[inline]
    pub unsafe fn hash_with_seed_abort(self, ptr: *mut Abort, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_allocate_elements_array(self, ptr: *mut AllocateElementsArray, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_allocation_block(self, ptr: *mut AllocationBlock, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_arguments_elements(self, ptr: *mut ArgumentsElements, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_arguments_length(self, ptr: *mut ArgumentsLength, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_assert_escape_analysis_elided(
        self,
        ptr: *mut AssertEscapeAnalysisElided,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_assert_int32(self, ptr: *mut AssertInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_assert_peeled(self, ptr: *mut AssertPeeled, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_assert_range_float64(self, ptr: *mut AssertRangeFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_assert_range_int32(self, ptr: *mut AssertRangeInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_assume_map(self, ptr: *mut AssumeMap, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_assume_type(self, ptr: *mut AssumeType, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_bigint_binary_operation(self, ptr: *mut BigIntBinaryOperation, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_bigint_compare(self, ptr: *mut BigIntCompare, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_bigint_negate(self, ptr: *mut BigIntNegate, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_float64_compare(
        self,
        ptr: *mut BranchIfFloat64Compare,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_float64_is_hole(
        self,
        ptr: *mut BranchIfFloat64IsHole,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_float64_is_undefined_or_hole(
        self,
        ptr: *mut BranchIfFloat64IsUndefinedOrHole,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_float64_to_boolean_true(
        self,
        ptr: *mut BranchIfFloat64ToBooleanTrue,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_holey_float64_to_boolean_true(
        self,
        ptr: *mut BranchIfHoleyFloat64ToBooleanTrue,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_int32_bitwise_and_non_zero(
        self,
        ptr: *mut BranchIfInt32BitwiseAndNonZero,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_int32_compare(self, ptr: *mut BranchIfInt32Compare, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_int32_to_boolean_true(
        self,
        ptr: *mut BranchIfInt32ToBooleanTrue,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_int_ptr_to_boolean_true(
        self,
        ptr: *mut BranchIfIntPtrToBooleanTrue,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_js_receiver(self, ptr: *mut BranchIfJSReceiver, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_reference_equal(
        self,
        ptr: *mut BranchIfReferenceEqual,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_root_constant(self, ptr: *mut BranchIfRootConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_smi(self, ptr: *mut BranchIfSmi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_to_boolean_true(
        self,
        ptr: *mut BranchIfToBooleanTrue,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_typed_array_bounds(
        self,
        ptr: *mut BranchIfTypedArrayBounds,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_uint32_compare(self, ptr: *mut BranchIfUint32Compare, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_undefined_or_null(
        self,
        ptr: *mut BranchIfUndefinedOrNull,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_undetectable(self, ptr: *mut BranchIfUndetectable, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_builtin_string_from_char_code(
        self,
        ptr: *mut BuiltinStringFromCharCode,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_builtin_string_prototype_char_code_or_code_point_at(
        self,
        ptr: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call(self, ptr: *mut Call, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_builtin(self, ptr: *mut CallBuiltin, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_forward_varargs(self, ptr: *mut CallForwardVarargs, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_known_api_function(self, ptr: *mut CallKnownApiFunction, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_known_builtin(self, ptr: *mut CallKnownBuiltin, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_known_js_function(self, ptr: *mut CallKnownJSFunction, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_runtime(self, ptr: *mut CallRuntime, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_self(self, ptr: *mut CallSelf, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_with_array_like(self, ptr: *mut CallWithArrayLike, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_with_spread(self, ptr: *mut CallWithSpread, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_change_float64_to_holey_float64(
        self,
        ptr: *mut ChangeFloat64ToHoleyFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_change_int32_to_float64(self, ptr: *mut ChangeInt32ToFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_change_int32_to_holey_float64(
        self,
        ptr: *mut ChangeInt32ToHoleyFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_change_int_ptr_to_float64(
        self,
        ptr: *mut ChangeIntPtrToFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_change_uint32_to_float64(self, ptr: *mut ChangeUint32ToFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_change_uint32_to_holey_float64(
        self,
        ptr: *mut ChangeUint32ToHoleyFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_cache_indices_not_cleared(
        self,
        ptr: *mut CheckCacheIndicesNotCleared,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_construct_result(self, ptr: *mut CheckConstructResult, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_derived_construct_result(
        self,
        ptr: *mut CheckDerivedConstructResult,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_detectable_callable(
        self,
        ptr: *mut CheckDetectableCallable,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_dynamic_value(self, ptr: *mut CheckDynamicValue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_float64_is_smi(self, ptr: *mut CheckFloat64IsSmi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_float64_same_value(self, ptr: *mut CheckFloat64SameValue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_heap_object(self, ptr: *mut CheckHeapObject, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_holey_float64_is_smi(
        self,
        ptr: *mut CheckHoleyFloat64IsSmi,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_holey_float64_not_hole_or_undefined(
        self,
        ptr: *mut CheckHoleyFloat64NotHoleOrUndefined,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_homomorphic_map(self, ptr: *mut CheckHomomorphicMap, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_instance_type(self, ptr: *mut CheckInstanceType, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_int32_condition(self, ptr: *mut CheckInt32Condition, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_int32_is_smi(self, ptr: *mut CheckInt32IsSmi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_int_ptr_is_smi(self, ptr: *mut CheckIntPtrIsSmi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_js_data_view_bounds(
        self,
        ptr: *mut CheckJSDataViewBounds,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_js_receiver_or_null_or_undefined(
        self,
        ptr: *mut CheckJSReceiverOrNullOrUndefined,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_maglev_type(self, ptr: *mut CheckMaglevType, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_maps(self, ptr: *mut CheckMaps, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_maps_with_already_loaded_map(
        self,
        ptr: *mut CheckMapsWithAlreadyLoadedMap,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_maps_with_migration(
        self,
        ptr: *mut CheckMapsWithMigration,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_maps_with_migration_and_deopt(
        self,
        ptr: *mut CheckMapsWithMigrationAndDeopt,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_not_hole(self, ptr: *mut CheckNotHole, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_not_undefined(self, ptr: *mut CheckNotUndefined, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_number(self, ptr: *mut CheckNumber, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_smi(self, ptr: *mut CheckSmi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_string(self, ptr: *mut CheckString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_string_or_oddball(self, ptr: *mut CheckStringOrOddball, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_string_or_string_wrapper(
        self,
        ptr: *mut CheckStringOrStringWrapper,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_symbol(self, ptr: *mut CheckSymbol, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_typed_array_bounds(self, ptr: *mut CheckTypedArrayBounds, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_typed_array_valid(self, ptr: *mut CheckTypedArrayValid, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_uint32_is_smi(self, ptr: *mut CheckUint32IsSmi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_value(self, ptr: *mut CheckValue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_value_equals_int32(self, ptr: *mut CheckValueEqualsInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_value_equals_string(
        self,
        ptr: *mut CheckValueEqualsString,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_float64_to_int32(self, ptr: *mut CheckedFloat64ToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_float64_to_smi_sized_int32(
        self,
        ptr: *mut CheckedFloat64ToSmiSizedInt32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_float64_to_uint32(
        self,
        ptr: *mut CheckedFloat64ToUint32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_holey_float64_to_float64(
        self,
        ptr: *mut CheckedHoleyFloat64ToFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_holey_float64_to_int32(
        self,
        ptr: *mut CheckedHoleyFloat64ToInt32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_holey_float64_to_smi_sized_int32(
        self,
        ptr: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_holey_float64_to_uint32(
        self,
        ptr: *mut CheckedHoleyFloat64ToUint32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_int32_to_uint32(self, ptr: *mut CheckedInt32ToUint32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_int_ptr_to_int32(self, ptr: *mut CheckedIntPtrToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_int_ptr_to_uint32(
        self,
        ptr: *mut CheckedIntPtrToUint32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_internalized_string(
        self,
        ptr: *mut CheckedInternalizedString,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_number_or_oddball_to_float64(
        self,
        ptr: *mut CheckedNumberOrOddballToFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_number_or_oddball_to_holey_float64(
        self,
        ptr: *mut CheckedNumberOrOddballToHoleyFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_number_or_oddball_to_uint8_clamped(
        self,
        ptr: *mut CheckedNumberOrOddballToUint8Clamped,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_number_to_float64(
        self,
        ptr: *mut CheckedNumberToFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_number_to_int32(self, ptr: *mut CheckedNumberToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_object_to_index(self, ptr: *mut CheckedObjectToIndex, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_decrement(self, ptr: *mut CheckedSmiDecrement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_increment(self, ptr: *mut CheckedSmiIncrement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_sized_int32(self, ptr: *mut CheckedSmiSizedInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_tag_float64(self, ptr: *mut CheckedSmiTagFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_tag_holey_float64(
        self,
        ptr: *mut CheckedSmiTagHoleyFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_tag_int32(self, ptr: *mut CheckedSmiTagInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_tag_int_ptr(self, ptr: *mut CheckedSmiTagIntPtr, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_tag_uint32(self, ptr: *mut CheckedSmiTagUint32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_untag(self, ptr: *mut CheckedSmiUntag, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_uint32_to_int32(self, ptr: *mut CheckedUint32ToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checkpointed_jump(self, ptr: *mut CheckpointedJump, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_cons_string_map(self, ptr: *mut ConsStringMap, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_constant_gap_move(self, ptr: *mut ConstantGapMove, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_construct(self, ptr: *mut Construct, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_construct_forward_varargs(
        self,
        ptr: *mut ConstructForwardVarargs,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_construct_with_spread(self, ptr: *mut ConstructWithSpread, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_convert_hole_to_undefined(
        self,
        ptr: *mut ConvertHoleToUndefined,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_convert_receiver(self, ptr: *mut ConvertReceiver, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_array_literal(self, ptr: *mut CreateArrayLiteral, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_closure(self, ptr: *mut CreateClosure, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_fast_array_elements(
        self,
        ptr: *mut CreateFastArrayElements,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_function_context(self, ptr: *mut CreateFunctionContext, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_object_literal(self, ptr: *mut CreateObjectLiteral, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_regexp_literal(self, ptr: *mut CreateRegExpLiteral, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_shallow_array_literal(
        self,
        ptr: *mut CreateShallowArrayLiteral,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_shallow_object_literal(
        self,
        ptr: *mut CreateShallowObjectLiteral,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_dead(self, ptr: *mut Dead, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_dead_value(self, ptr: *mut DeadValue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_debug_break(self, ptr: *mut DebugBreak, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_define_keyed_own_generic(self, ptr: *mut DefineKeyedOwnGeneric, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_define_named_own_generic(self, ptr: *mut DefineNamedOwnGeneric, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_delete_property(self, ptr: *mut DeleteProperty, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_deopt(self, ptr: *mut Deopt, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ensure_writable_fast_elements(
        self,
        ptr: *mut EnsureWritableFastElements,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_extend_properties_backing_store(
        self,
        ptr: *mut ExtendPropertiesBackingStore,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_fast_create_closure(self, ptr: *mut FastCreateClosure, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_abs(self, ptr: *mut Float64Abs, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_add(self, ptr: *mut Float64Add, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_compare(self, ptr: *mut Float64Compare, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_constant(self, ptr: *mut Float64Constant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_count_leading_zeros(
        self,
        ptr: *mut Float64CountLeadingZeros,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_divide(self, ptr: *mut Float64Divide, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_exponentiate(self, ptr: *mut Float64Exponentiate, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_ieee754_binary(self, ptr: *mut Float64Ieee754Binary, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_ieee754_unary(self, ptr: *mut Float64Ieee754Unary, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_max(self, ptr: *mut Float64Max, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_min(self, ptr: *mut Float64Min, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_modulus(self, ptr: *mut Float64Modulus, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_multiply(self, ptr: *mut Float64Multiply, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_negate(self, ptr: *mut Float64Negate, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_round(self, ptr: *mut Float64Round, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_round_to_float32(self, ptr: *mut Float64RoundToFloat32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_same_value(self, ptr: *mut Float64SameValue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_speculate_safe_add(
        self,
        ptr: *mut Float64SpeculateSafeAdd,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_sqrt(self, ptr: *mut Float64Sqrt, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_subtract(self, ptr: *mut Float64Subtract, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_to_boolean(self, ptr: *mut Float64ToBoolean, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_to_silenced_float64(
        self,
        ptr: *mut Float64ToSilencedFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_to_string(self, ptr: *mut Float64ToString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_to_tagged(self, ptr: *mut Float64ToTagged, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_to_uint8_clamped(self, ptr: *mut Float64ToUint8Clamped, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_for_in_next(self, ptr: *mut ForInNext, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_for_in_prepare(self, ptr: *mut ForInPrepare, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_fulfill_promise(self, ptr: *mut FulfillPromise, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_function_entry_stack_check(
        self,
        ptr: *mut FunctionEntryStackCheck,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_gap_move(self, ptr: *mut GapMove, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generator_restore_register(
        self,
        ptr: *mut GeneratorRestoreRegister,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generator_store(self, ptr: *mut GeneratorStore, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_add(self, ptr: *mut GenericAdd, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_bitwise_and(self, ptr: *mut GenericBitwiseAnd, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_bitwise_not(self, ptr: *mut GenericBitwiseNot, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_bitwise_or(self, ptr: *mut GenericBitwiseOr, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_bitwise_xor(self, ptr: *mut GenericBitwiseXor, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_decrement(self, ptr: *mut GenericDecrement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_divide(self, ptr: *mut GenericDivide, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_equal(self, ptr: *mut GenericEqual, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_exponentiate(self, ptr: *mut GenericExponentiate, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_greater_than(self, ptr: *mut GenericGreaterThan, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_greater_than_or_equal(
        self,
        ptr: *mut GenericGreaterThanOrEqual,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_increment(self, ptr: *mut GenericIncrement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_less_than(self, ptr: *mut GenericLessThan, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_less_than_or_equal(
        self,
        ptr: *mut GenericLessThanOrEqual,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_modulus(self, ptr: *mut GenericModulus, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_multiply(self, ptr: *mut GenericMultiply, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_negate(self, ptr: *mut GenericNegate, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_shift_left(self, ptr: *mut GenericShiftLeft, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_shift_right(self, ptr: *mut GenericShiftRight, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_shift_right_logical(
        self,
        ptr: *mut GenericShiftRightLogical,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_strict_equal(self, ptr: *mut GenericStrictEqual, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_subtract(self, ptr: *mut GenericSubtract, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_get_continuation_preserved_embedder_data(
        self,
        ptr: *mut GetContinuationPreservedEmbedderData,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_get_iterator(self, ptr: *mut GetIterator, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_get_keyed_generic(self, ptr: *mut GetKeyedGeneric, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_get_second_returned_value(
        self,
        ptr: *mut GetSecondReturnedValue,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_get_template_object(self, ptr: *mut GetTemplateObject, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_handle_no_heap_writes_interrupt(
        self,
        ptr: *mut HandleNoHeapWritesInterrupt,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_has_in_prototype_chain(self, ptr: *mut HasInPrototypeChain, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_heap_constant(self, ptr: *mut HeapConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_holey_float64_constant(self, ptr: *mut HoleyFloat64Constant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_holey_float64_is_undefined_or_hole(
        self,
        ptr: *mut HoleyFloat64IsUndefinedOrHole,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_holey_float64_to_tagged(self, ptr: *mut HoleyFloat64ToTagged, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_identity(self, ptr: *mut Identity, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_initial_value(self, ptr: *mut InitialValue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_inlined_allocation(self, ptr: *mut InlinedAllocation, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_abs_with_overflow(self, ptr: *mut Int32AbsWithOverflow, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_add(self, ptr: *mut Int32Add, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_add_with_overflow(self, ptr: *mut Int32AddWithOverflow, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_bitwise_and(self, ptr: *mut Int32BitwiseAnd, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_bitwise_not(self, ptr: *mut Int32BitwiseNot, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_bitwise_or(self, ptr: *mut Int32BitwiseOr, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_bitwise_xor(self, ptr: *mut Int32BitwiseXor, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_compare(self, ptr: *mut Int32Compare, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_constant(self, ptr: *mut Int32Constant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_count_leading_zeros(
        self,
        ptr: *mut Int32CountLeadingZeros,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_decrement(self, ptr: *mut Int32Decrement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_decrement_with_overflow(
        self,
        ptr: *mut Int32DecrementWithOverflow,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_divide(self, ptr: *mut Int32Divide, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_divide_with_overflow(
        self,
        ptr: *mut Int32DivideWithOverflow,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_increment(self, ptr: *mut Int32Increment, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_increment_with_overflow(
        self,
        ptr: *mut Int32IncrementWithOverflow,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_modulus_with_overflow(
        self,
        ptr: *mut Int32ModulusWithOverflow,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_multiply(self, ptr: *mut Int32Multiply, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_multiply_overflown_bits(
        self,
        ptr: *mut Int32MultiplyOverflownBits,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_multiply_with_overflow(
        self,
        ptr: *mut Int32MultiplyWithOverflow,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_negate_with_overflow(
        self,
        ptr: *mut Int32NegateWithOverflow,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_shift_left(self, ptr: *mut Int32ShiftLeft, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_shift_right(self, ptr: *mut Int32ShiftRight, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_shift_right_logical(
        self,
        ptr: *mut Int32ShiftRightLogical,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_subtract(self, ptr: *mut Int32Subtract, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_subtract_with_overflow(
        self,
        ptr: *mut Int32SubtractWithOverflow,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_to_boolean(self, ptr: *mut Int32ToBoolean, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_to_number(self, ptr: *mut Int32ToNumber, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_to_string(self, ptr: *mut Int32ToString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_to_uint8_clamped(self, ptr: *mut Int32ToUint8Clamped, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int_ptr_constant(self, ptr: *mut IntPtrConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int_ptr_to_boolean(self, ptr: *mut IntPtrToBoolean, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int_ptr_to_number(self, ptr: *mut IntPtrToNumber, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_jump(self, ptr: *mut Jump, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_jump_loop(self, ptr: *mut JumpLoop, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_context_slot(self, ptr: *mut LoadContextSlot, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_context_slot_no_cells(
        self,
        ptr: *mut LoadContextSlotNoCells,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_data_view_byte_length(
        self,
        ptr: *mut LoadDataViewByteLength,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_data_view_data_pointer(
        self,
        ptr: *mut LoadDataViewDataPointer,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_dictionary_field(self, ptr: *mut LoadDictionaryField, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_double_constant_typed_array_element(
        self,
        ptr: *mut LoadDoubleConstantTypedArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_double_data_view_element(
        self,
        ptr: *mut LoadDoubleDataViewElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_double_typed_array_element(
        self,
        ptr: *mut LoadDoubleTypedArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_enum_cache_length(self, ptr: *mut LoadEnumCacheLength, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_fixed_array_element(self, ptr: *mut LoadFixedArrayElement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_fixed_double_array_element(
        self,
        ptr: *mut LoadFixedDoubleArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_float64(self, ptr: *mut LoadFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_global(self, ptr: *mut LoadGlobal, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_holey_fixed_double_array_element(
        self,
        ptr: *mut LoadHoleyFixedDoubleArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_int32(self, ptr: *mut LoadInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_int32_data_view_element(
        self,
        ptr: *mut LoadInt32DataViewElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_named_from_super_generic(
        self,
        ptr: *mut LoadNamedFromSuperGeneric,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_named_generic(self, ptr: *mut LoadNamedGeneric, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_signed_int_constant_typed_array_element(
        self,
        ptr: *mut LoadSignedIntConstantTypedArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_signed_int_typed_array_element(
        self,
        ptr: *mut LoadSignedIntTypedArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_tagged_field(self, ptr: *mut LoadTaggedField, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_tagged_field_by_field_index(
        self,
        ptr: *mut LoadTaggedFieldByFieldIndex,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_typed_array_length(self, ptr: *mut LoadTypedArrayLength, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_uint32_data_view_element(
        self,
        ptr: *mut LoadUint32DataViewElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_unsigned_int_constant_typed_array_element(
        self,
        ptr: *mut LoadUnsignedIntConstantTypedArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_unsigned_int_typed_array_element(
        self,
        ptr: *mut LoadUnsignedIntTypedArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_logical_not(self, ptr: *mut LogicalNot, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_major_gc_for_compiler_testing(
        self,
        ptr: *mut MajorGCForCompilerTesting,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_map_prototype_get(self, ptr: *mut MapPrototypeGet, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_map_prototype_get_int32_key(
        self,
        ptr: *mut MapPrototypeGetInt32Key,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_maybe_grow_fast_elements(self, ptr: *mut MaybeGrowFastElements, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_migrate_map_if_needed(self, ptr: *mut MigrateMapIfNeeded, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_new_cons_string(self, ptr: *mut NewConsString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_number_to_string(self, ptr: *mut NumberToString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_object_is_array(self, ptr: *mut ObjectIsArray, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_phi(self, ptr: *mut Phi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_process_wasm_argument(self, ptr: *mut ProcessWasmArgument, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_reduce_interrupt_budget_for_loop(
        self,
        ptr: *mut ReduceInterruptBudgetForLoop,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_reduce_interrupt_budget_for_return(
        self,
        ptr: *mut ReduceInterruptBudgetForReturn,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_register_input(self, ptr: *mut RegisterInput, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_rest_length(self, ptr: *mut RestLength, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_retain(self, ptr: *mut Retain, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_return(self, ptr: *mut Return, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_returned_value(self, ptr: *mut ReturnedValue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_root_constant(self, ptr: *mut RootConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_set_continuation_preserved_embedder_data(
        self,
        ptr: *mut SetContinuationPreservedEmbedderData,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_set_keyed_generic(self, ptr: *mut SetKeyedGeneric, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_set_named_generic(self, ptr: *mut SetNamedGeneric, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_set_pending_message(self, ptr: *mut SetPendingMessage, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_set_prototype_has(self, ptr: *mut SetPrototypeHas, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_smi_constant(self, ptr: *mut SmiConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_smi_to_string(self, ptr: *mut SmiToString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_context_slot_with_write_barrier(
        self,
        ptr: *mut StoreContextSlotWithWriteBarrier,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_double_constant_typed_array_element(
        self,
        ptr: *mut StoreDoubleConstantTypedArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_double_data_view_element(
        self,
        ptr: *mut StoreDoubleDataViewElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_double_typed_array_element(
        self,
        ptr: *mut StoreDoubleTypedArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_fixed_array_element_no_write_barrier(
        self,
        ptr: *mut StoreFixedArrayElementNoWriteBarrier,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_fixed_array_element_with_write_barrier(
        self,
        ptr: *mut StoreFixedArrayElementWithWriteBarrier,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_fixed_double_array_element(
        self,
        ptr: *mut StoreFixedDoubleArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_fixed_double_array_hole(
        self,
        ptr: *mut StoreFixedDoubleArrayHole,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_fixed_holey_double_array_element(
        self,
        ptr: *mut StoreFixedHoleyDoubleArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_float64(self, ptr: *mut StoreFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_float64_context_cell(
        self,
        ptr: *mut StoreFloat64ContextCell,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_global(self, ptr: *mut StoreGlobal, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_in_array_literal_generic(
        self,
        ptr: *mut StoreInArrayLiteralGeneric,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_int32(self, ptr: *mut StoreInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_int32_context_cell(self, ptr: *mut StoreInt32ContextCell, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_int32_data_view_element(
        self,
        ptr: *mut StoreInt32DataViewElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_int_constant_typed_array_element(
        self,
        ptr: *mut StoreIntConstantTypedArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_int_typed_array_element(
        self,
        ptr: *mut StoreIntTypedArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_map(self, ptr: *mut StoreMap, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_smi_context_cell(self, ptr: *mut StoreSmiContextCell, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_tagged_field_no_write_barrier(
        self,
        ptr: *mut StoreTaggedFieldNoWriteBarrier,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_tagged_field_with_write_barrier(
        self,
        ptr: *mut StoreTaggedFieldWithWriteBarrier,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_trusted_pointer_field_with_write_barrier(
        self,
        ptr: *mut StoreTrustedPointerFieldWithWriteBarrier,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_at(self, ptr: *mut StringAt, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_concat(self, ptr: *mut StringConcat, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_equal(self, ptr: *mut StringEqual, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_index_of(self, ptr: *mut StringIndexOf, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_length(self, ptr: *mut StringLength, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_locale_compare_intl(
        self,
        ptr: *mut StringLocaleCompareIntl,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_slice(self, ptr: *mut StringSlice, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_substring(self, ptr: *mut StringSubstring, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_switch(self, ptr: *mut Switch, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_tagged_count_leading_zeros(
        self,
        ptr: *mut TaggedCountLeadingZeros,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_tagged_equal(self, ptr: *mut TaggedEqual, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_tagged_index_constant(self, ptr: *mut TaggedIndexConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_tagged_not_equal(self, ptr: *mut TaggedNotEqual, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_test_instance_of(self, ptr: *mut TestInstanceOf, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_test_type_of(self, ptr: *mut TestTypeOf, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_test_undetectable(self, ptr: *mut TestUndetectable, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_throw(self, ptr: *mut Throw, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_throw_if_not_callable(self, ptr: *mut ThrowIfNotCallable, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_throw_if_not_super_constructor(
        self,
        ptr: *mut ThrowIfNotSuperConstructor,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_throw_reference_error_if_tdz_hole(
        self,
        ptr: *mut ThrowReferenceErrorIfTdzHole,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_throw_super_already_called_if_not_tdz_hole(
        self,
        ptr: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_throw_super_not_called_if_tdz_hole(
        self,
        ptr: *mut ThrowSuperNotCalledIfTdzHole,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_to_boolean(self, ptr: *mut ToBoolean, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_to_boolean_logical_not(self, ptr: *mut ToBooleanLogicalNot, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_to_name(self, ptr: *mut ToName, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_to_number_or_numeric(self, ptr: *mut ToNumberOrNumeric, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_to_object(self, ptr: *mut ToObject, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_to_string(self, ptr: *mut ToString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_transition_and_store_array_element(
        self,
        ptr: *mut TransitionAndStoreArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_transition_elements_kind(
        self,
        ptr: *mut TransitionElementsKind,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_transition_elements_kind_or_check_map(
        self,
        ptr: *mut TransitionElementsKindOrCheckMap,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_trap(self, ptr: *mut Trap, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_truncate_checked_number_as_safe_int_to_int32(
        self,
        ptr: *mut TruncateCheckedNumberAsSafeIntToInt32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_truncate_checked_number_or_oddball_to_int32(
        self,
        ptr: *mut TruncateCheckedNumberOrOddballToInt32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_truncate_float64_as_safe_int_to_int32(
        self,
        ptr: *mut TruncateFloat64AsSafeIntToInt32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_truncate_float64_to_int32(
        self,
        ptr: *mut TruncateFloat64ToInt32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_truncate_holey_float64_as_safe_int_to_int32(
        self,
        ptr: *mut TruncateHoleyFloat64AsSafeIntToInt32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_truncate_holey_float64_to_int32(
        self,
        ptr: *mut TruncateHoleyFloat64ToInt32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_truncate_uint32_to_int32(self, ptr: *mut TruncateUint32ToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_truncate_unsafe_number_as_safe_int_to_int32(
        self,
        ptr: *mut TruncateUnsafeNumberAsSafeIntToInt32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_truncate_unsafe_number_or_oddball_to_int32(
        self,
        ptr: *mut TruncateUnsafeNumberOrOddballToInt32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_trusted_constant(self, ptr: *mut TrustedConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_turbofan_static_assert(self, ptr: *mut TurbofanStaticAssert, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_uint32_constant(self, ptr: *mut Uint32Constant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_uint32_to_number(self, ptr: *mut Uint32ToNumber, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_uint32_to_uint8_clamped(self, ptr: *mut Uint32ToUint8Clamped, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_float64_to_holey_float64(
        self,
        ptr: *mut UnsafeFloat64ToHoleyFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_float64_to_int32(self, ptr: *mut UnsafeFloat64ToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_holey_float64_to_float64(
        self,
        ptr: *mut UnsafeHoleyFloat64ToFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_holey_float64_to_int32(
        self,
        ptr: *mut UnsafeHoleyFloat64ToInt32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_int32_to_uint32(self, ptr: *mut UnsafeInt32ToUint32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_number_or_oddball_to_float64(
        self,
        ptr: *mut UnsafeNumberOrOddballToFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_number_or_oddball_to_holey_float64(
        self,
        ptr: *mut UnsafeNumberOrOddballToHoleyFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_number_to_float64(self, ptr: *mut UnsafeNumberToFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_smi_tag_float64(self, ptr: *mut UnsafeSmiTagFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_smi_tag_holey_float64(
        self,
        ptr: *mut UnsafeSmiTagHoleyFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_smi_tag_int32(self, ptr: *mut UnsafeSmiTagInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_smi_tag_int_ptr(self, ptr: *mut UnsafeSmiTagIntPtr, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_smi_tag_uint32(self, ptr: *mut UnsafeSmiTagUint32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_smi_untag(self, ptr: *mut UnsafeSmiUntag, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unwrap_string_wrapper(self, ptr: *mut UnwrapStringWrapper, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_update_js_array_length(self, ptr: *mut UpdateJSArrayLength, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_weak_map_prototype_get(self, ptr: *mut WeakMapPrototypeGet, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const NodeBase, *const NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }
}

impl<T: Copy> HashEqHash<*mut T> {
    #[inline]
    pub unsafe fn hash_with_seed_ptr_2<U: Copy>(self, ptr: *mut U, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<*const T, *const T>(
            Hash::<*const T> { _empty: 0, _of: std::marker::PhantomData },
            ptr as *const T,
            seed,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEqEq<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> HashEqEq<*const T> {
    #[inline]
    pub unsafe fn call_ptr(self, a: *const T, b: *const T) -> bool { a == b }

    #[inline]
    pub unsafe fn call_ptr_2(self, a: *const T, b: *mut T) -> bool { a == b as *const T }
}

impl<T: Copy> HashEqEq<*mut T> {
    #[inline]
    pub unsafe fn call<U: Copy>(self, a: *mut T, b: *mut U) -> bool { a as *const T == b as *const T }
}

impl HashEqEq<*mut Isolate> {
    #[inline]
    pub unsafe fn call_mutrtcvoid(self, a: *mut Isolate, b: *const *mut rt::c_void) -> bool {
        (a as *const Isolate).is_null()
    }
}

impl HashEqEq<*mut NodeBase> {
    #[inline]
    pub unsafe fn call_abort(self, a: *mut NodeBase, b: *mut Abort) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_allocate_elements_array(self, a: *mut NodeBase, b: *mut AllocateElementsArray) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_allocation_block(self, a: *mut NodeBase, b: *mut AllocationBlock) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_arguments_elements(self, a: *mut NodeBase, b: *mut ArgumentsElements) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_arguments_length(self, a: *mut NodeBase, b: *mut ArgumentsLength) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_assert_escape_analysis_elided(
        self,
        a: *mut NodeBase,
        b: *mut AssertEscapeAnalysisElided,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_assert_int32(self, a: *mut NodeBase, b: *mut AssertInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_assert_peeled(self, a: *mut NodeBase, b: *mut AssertPeeled) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_assert_range_float64(self, a: *mut NodeBase, b: *mut AssertRangeFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_assert_range_int32(self, a: *mut NodeBase, b: *mut AssertRangeInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_assume_map(self, a: *mut NodeBase, b: *mut AssumeMap) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_assume_type(self, a: *mut NodeBase, b: *mut AssumeType) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base
    }

    #[inline]
    pub unsafe fn call_bigint_binary_operation(self, a: *mut NodeBase, b: *mut BigIntBinaryOperation) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_bigint_compare(self, a: *mut NodeBase, b: *mut BigIntCompare) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_bigint_negate(self, a: *mut NodeBase, b: *mut BigIntNegate) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_branch_if_float64_compare(self, a: *mut NodeBase, b: *mut BranchIfFloat64Compare) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_branch_if_float64_is_hole(self, a: *mut NodeBase, b: *mut BranchIfFloat64IsHole) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_branch_if_float64_is_undefined_or_hole(
        self,
        a: *mut NodeBase,
        b: *mut BranchIfFloat64IsUndefinedOrHole,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_branch_if_float64_to_boolean_true(
        self,
        a: *mut NodeBase,
        b: *mut BranchIfFloat64ToBooleanTrue,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_branch_if_holey_float64_to_boolean_true(
        self,
        a: *mut NodeBase,
        b: *mut BranchIfHoleyFloat64ToBooleanTrue,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_branch_if_int32_bitwise_and_non_zero(
        self,
        a: *mut NodeBase,
        b: *mut BranchIfInt32BitwiseAndNonZero,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_branch_if_int32_compare(self, a: *mut NodeBase, b: *mut BranchIfInt32Compare) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_branch_if_int32_to_boolean_true(
        self,
        a: *mut NodeBase,
        b: *mut BranchIfInt32ToBooleanTrue,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_branch_if_int_ptr_to_boolean_true(
        self,
        a: *mut NodeBase,
        b: *mut BranchIfIntPtrToBooleanTrue,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_branch_if_js_receiver(self, a: *mut NodeBase, b: *mut BranchIfJSReceiver) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_branch_if_reference_equal(self, a: *mut NodeBase, b: *mut BranchIfReferenceEqual) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_branch_if_root_constant(self, a: *mut NodeBase, b: *mut BranchIfRootConstant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_branch_if_smi(self, a: *mut NodeBase, b: *mut BranchIfSmi) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_branch_if_to_boolean_true(self, a: *mut NodeBase, b: *mut BranchIfToBooleanTrue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_branch_if_typed_array_bounds(self, a: *mut NodeBase, b: *mut BranchIfTypedArrayBounds) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_branch_if_uint32_compare(self, a: *mut NodeBase, b: *mut BranchIfUint32Compare) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_branch_if_undefined_or_null(self, a: *mut NodeBase, b: *mut BranchIfUndefinedOrNull) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_branch_if_undetectable(self, a: *mut NodeBase, b: *mut BranchIfUndetectable) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_builtin_string_from_char_code(
        self,
        a: *mut NodeBase,
        b: *mut BuiltinStringFromCharCode,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_builtin_string_prototype_char_code_or_code_point_at(
        self,
        a: *mut NodeBase,
        b: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_call(self, a: *mut NodeBase, b: *mut Call) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_call_builtin(self, a: *mut NodeBase, b: *mut CallBuiltin) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_call_forward_varargs(self, a: *mut NodeBase, b: *mut CallForwardVarargs) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_call_known_api_function(self, a: *mut NodeBase, b: *mut CallKnownApiFunction) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_call_known_builtin(self, a: *mut NodeBase, b: *mut CallKnownBuiltin) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_call_known_js_function(self, a: *mut NodeBase, b: *mut CallKnownJSFunction) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_call_runtime(self, a: *mut NodeBase, b: *mut CallRuntime) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_call_self(self, a: *mut NodeBase, b: *mut CallSelf) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_call_with_array_like(self, a: *mut NodeBase, b: *mut CallWithArrayLike) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_call_with_spread(self, a: *mut NodeBase, b: *mut CallWithSpread) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_change_float64_to_holey_float64(
        self,
        a: *mut NodeBase,
        b: *mut ChangeFloat64ToHoleyFloat64,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_change_int32_to_float64(self, a: *mut NodeBase, b: *mut ChangeInt32ToFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_change_int32_to_holey_float64(
        self,
        a: *mut NodeBase,
        b: *mut ChangeInt32ToHoleyFloat64,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_change_int_ptr_to_float64(self, a: *mut NodeBase, b: *mut ChangeIntPtrToFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_change_uint32_to_float64(self, a: *mut NodeBase, b: *mut ChangeUint32ToFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_change_uint32_to_holey_float64(
        self,
        a: *mut NodeBase,
        b: *mut ChangeUint32ToHoleyFloat64,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_cache_indices_not_cleared(
        self,
        a: *mut NodeBase,
        b: *mut CheckCacheIndicesNotCleared,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_construct_result(self, a: *mut NodeBase, b: *mut CheckConstructResult) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_derived_construct_result(
        self,
        a: *mut NodeBase,
        b: *mut CheckDerivedConstructResult,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_detectable_callable(self, a: *mut NodeBase, b: *mut CheckDetectableCallable) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_dynamic_value(self, a: *mut NodeBase, b: *mut CheckDynamicValue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_float64_is_smi(self, a: *mut NodeBase, b: *mut CheckFloat64IsSmi) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_float64_same_value(self, a: *mut NodeBase, b: *mut CheckFloat64SameValue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_heap_object(self, a: *mut NodeBase, b: *mut CheckHeapObject) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_holey_float64_is_smi(self, a: *mut NodeBase, b: *mut CheckHoleyFloat64IsSmi) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_holey_float64_not_hole_or_undefined(
        self,
        a: *mut NodeBase,
        b: *mut CheckHoleyFloat64NotHoleOrUndefined,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_homomorphic_map(self, a: *mut NodeBase, b: *mut CheckHomomorphicMap) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_instance_type(self, a: *mut NodeBase, b: *mut CheckInstanceType) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_int32_condition(self, a: *mut NodeBase, b: *mut CheckInt32Condition) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_int32_is_smi(self, a: *mut NodeBase, b: *mut CheckInt32IsSmi) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_int_ptr_is_smi(self, a: *mut NodeBase, b: *mut CheckIntPtrIsSmi) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_js_data_view_bounds(self, a: *mut NodeBase, b: *mut CheckJSDataViewBounds) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_js_receiver_or_null_or_undefined(
        self,
        a: *mut NodeBase,
        b: *mut CheckJSReceiverOrNullOrUndefined,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_maglev_type(self, a: *mut NodeBase, b: *mut CheckMaglevType) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_maps(self, a: *mut NodeBase, b: *mut CheckMaps) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_maps_with_already_loaded_map(
        self,
        a: *mut NodeBase,
        b: *mut CheckMapsWithAlreadyLoadedMap,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_maps_with_migration(self, a: *mut NodeBase, b: *mut CheckMapsWithMigration) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_maps_with_migration_and_deopt(
        self,
        a: *mut NodeBase,
        b: *mut CheckMapsWithMigrationAndDeopt,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_not_hole(self, a: *mut NodeBase, b: *mut CheckNotHole) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_not_undefined(self, a: *mut NodeBase, b: *mut CheckNotUndefined) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_number(self, a: *mut NodeBase, b: *mut CheckNumber) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_smi(self, a: *mut NodeBase, b: *mut CheckSmi) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_string(self, a: *mut NodeBase, b: *mut CheckString) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_string_or_oddball(self, a: *mut NodeBase, b: *mut CheckStringOrOddball) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_string_or_string_wrapper(
        self,
        a: *mut NodeBase,
        b: *mut CheckStringOrStringWrapper,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_symbol(self, a: *mut NodeBase, b: *mut CheckSymbol) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_typed_array_bounds(self, a: *mut NodeBase, b: *mut CheckTypedArrayBounds) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_typed_array_valid(self, a: *mut NodeBase, b: *mut CheckTypedArrayValid) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_uint32_is_smi(self, a: *mut NodeBase, b: *mut CheckUint32IsSmi) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_value(self, a: *mut NodeBase, b: *mut CheckValue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_value_equals_int32(self, a: *mut NodeBase, b: *mut CheckValueEqualsInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_check_value_equals_string(self, a: *mut NodeBase, b: *mut CheckValueEqualsString) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_float64_to_int32(self, a: *mut NodeBase, b: *mut CheckedFloat64ToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_float64_to_smi_sized_int32(
        self,
        a: *mut NodeBase,
        b: *mut CheckedFloat64ToSmiSizedInt32,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_float64_to_uint32(self, a: *mut NodeBase, b: *mut CheckedFloat64ToUint32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_holey_float64_to_float64(
        self,
        a: *mut NodeBase,
        b: *mut CheckedHoleyFloat64ToFloat64,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_holey_float64_to_int32(
        self,
        a: *mut NodeBase,
        b: *mut CheckedHoleyFloat64ToInt32,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_holey_float64_to_smi_sized_int32(
        self,
        a: *mut NodeBase,
        b: *mut CheckedHoleyFloat64ToSmiSizedInt32,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_holey_float64_to_uint32(
        self,
        a: *mut NodeBase,
        b: *mut CheckedHoleyFloat64ToUint32,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_int32_to_uint32(self, a: *mut NodeBase, b: *mut CheckedInt32ToUint32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_int_ptr_to_int32(self, a: *mut NodeBase, b: *mut CheckedIntPtrToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_int_ptr_to_uint32(self, a: *mut NodeBase, b: *mut CheckedIntPtrToUint32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_internalized_string(self, a: *mut NodeBase, b: *mut CheckedInternalizedString) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_number_or_oddball_to_float64(
        self,
        a: *mut NodeBase,
        b: *mut CheckedNumberOrOddballToFloat64,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_checked_number_or_oddball_to_holey_float64(
        self,
        a: *mut NodeBase,
        b: *mut CheckedNumberOrOddballToHoleyFloat64,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_checked_number_or_oddball_to_uint8_clamped(
        self,
        a: *mut NodeBase,
        b: *mut CheckedNumberOrOddballToUint8Clamped,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_number_to_float64(self, a: *mut NodeBase, b: *mut CheckedNumberToFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_number_to_int32(self, a: *mut NodeBase, b: *mut CheckedNumberToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_object_to_index(self, a: *mut NodeBase, b: *mut CheckedObjectToIndex) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_smi_decrement(self, a: *mut NodeBase, b: *mut CheckedSmiDecrement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_smi_increment(self, a: *mut NodeBase, b: *mut CheckedSmiIncrement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_smi_sized_int32(self, a: *mut NodeBase, b: *mut CheckedSmiSizedInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_smi_tag_float64(self, a: *mut NodeBase, b: *mut CheckedSmiTagFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_smi_tag_holey_float64(
        self,
        a: *mut NodeBase,
        b: *mut CheckedSmiTagHoleyFloat64,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_smi_tag_int32(self, a: *mut NodeBase, b: *mut CheckedSmiTagInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_smi_tag_int_ptr(self, a: *mut NodeBase, b: *mut CheckedSmiTagIntPtr) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_smi_tag_uint32(self, a: *mut NodeBase, b: *mut CheckedSmiTagUint32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_smi_untag(self, a: *mut NodeBase, b: *mut CheckedSmiUntag) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checked_uint32_to_int32(self, a: *mut NodeBase, b: *mut CheckedUint32ToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_checkpointed_jump(self, a: *mut NodeBase, b: *mut CheckpointedJump) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_cons_string_map(self, a: *mut NodeBase, b: *mut ConsStringMap) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_constant_gap_move(self, a: *mut NodeBase, b: *mut ConstantGapMove) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_construct(self, a: *mut NodeBase, b: *mut Construct) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_construct_forward_varargs(self, a: *mut NodeBase, b: *mut ConstructForwardVarargs) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_construct_with_spread(self, a: *mut NodeBase, b: *mut ConstructWithSpread) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_convert_hole_to_undefined(self, a: *mut NodeBase, b: *mut ConvertHoleToUndefined) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_convert_receiver(self, a: *mut NodeBase, b: *mut ConvertReceiver) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_create_array_literal(self, a: *mut NodeBase, b: *mut CreateArrayLiteral) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_create_closure(self, a: *mut NodeBase, b: *mut CreateClosure) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_create_fast_array_elements(self, a: *mut NodeBase, b: *mut CreateFastArrayElements) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_create_function_context(self, a: *mut NodeBase, b: *mut CreateFunctionContext) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_create_object_literal(self, a: *mut NodeBase, b: *mut CreateObjectLiteral) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_create_regexp_literal(self, a: *mut NodeBase, b: *mut CreateRegExpLiteral) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_create_shallow_array_literal(self, a: *mut NodeBase, b: *mut CreateShallowArrayLiteral) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_create_shallow_object_literal(
        self,
        a: *mut NodeBase,
        b: *mut CreateShallowObjectLiteral,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_dead(self, a: *mut NodeBase, b: *mut Dead) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_dead_value(self, a: *mut NodeBase, b: *mut DeadValue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_debug_break(self, a: *mut NodeBase, b: *mut DebugBreak) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_define_keyed_own_generic(self, a: *mut NodeBase, b: *mut DefineKeyedOwnGeneric) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_define_named_own_generic(self, a: *mut NodeBase, b: *mut DefineNamedOwnGeneric) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_delete_property(self, a: *mut NodeBase, b: *mut DeleteProperty) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_deopt(self, a: *mut NodeBase, b: *mut Deopt) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_ensure_writable_fast_elements(
        self,
        a: *mut NodeBase,
        b: *mut EnsureWritableFastElements,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_extend_properties_backing_store(
        self,
        a: *mut NodeBase,
        b: *mut ExtendPropertiesBackingStore,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_fast_create_closure(self, a: *mut NodeBase, b: *mut FastCreateClosure) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_abs(self, a: *mut NodeBase, b: *mut Float64Abs) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_add(self, a: *mut NodeBase, b: *mut Float64Add) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_compare(self, a: *mut NodeBase, b: *mut Float64Compare) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_constant(self, a: *mut NodeBase, b: *mut Float64Constant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_count_leading_zeros(self, a: *mut NodeBase, b: *mut Float64CountLeadingZeros) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_divide(self, a: *mut NodeBase, b: *mut Float64Divide) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_exponentiate(self, a: *mut NodeBase, b: *mut Float64Exponentiate) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_ieee754_binary(self, a: *mut NodeBase, b: *mut Float64Ieee754Binary) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_float64_ieee754_unary(self, a: *mut NodeBase, b: *mut Float64Ieee754Unary) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_float64_max(self, a: *mut NodeBase, b: *mut Float64Max) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_min(self, a: *mut NodeBase, b: *mut Float64Min) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_modulus(self, a: *mut NodeBase, b: *mut Float64Modulus) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_multiply(self, a: *mut NodeBase, b: *mut Float64Multiply) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_negate(self, a: *mut NodeBase, b: *mut Float64Negate) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_round(self, a: *mut NodeBase, b: *mut Float64Round) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_float64_round_to_float32(self, a: *mut NodeBase, b: *mut Float64RoundToFloat32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_same_value(self, a: *mut NodeBase, b: *mut Float64SameValue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_speculate_safe_add(self, a: *mut NodeBase, b: *mut Float64SpeculateSafeAdd) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_sqrt(self, a: *mut NodeBase, b: *mut Float64Sqrt) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_subtract(self, a: *mut NodeBase, b: *mut Float64Subtract) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_to_boolean(self, a: *mut NodeBase, b: *mut Float64ToBoolean) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_to_silenced_float64(self, a: *mut NodeBase, b: *mut Float64ToSilencedFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_to_string(self, a: *mut NodeBase, b: *mut Float64ToString) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_to_tagged(self, a: *mut NodeBase, b: *mut Float64ToTagged) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_float64_to_uint8_clamped(self, a: *mut NodeBase, b: *mut Float64ToUint8Clamped) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_for_in_next(self, a: *mut NodeBase, b: *mut ForInNext) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_for_in_prepare(self, a: *mut NodeBase, b: *mut ForInPrepare) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_fulfill_promise(self, a: *mut NodeBase, b: *mut FulfillPromise) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_function_entry_stack_check(self, a: *mut NodeBase, b: *mut FunctionEntryStackCheck) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_gap_move(self, a: *mut NodeBase, b: *mut GapMove) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generator_restore_register(self, a: *mut NodeBase, b: *mut GeneratorRestoreRegister) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_generator_store(self, a: *mut NodeBase, b: *mut GeneratorStore) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_add(self, a: *mut NodeBase, b: *mut GenericAdd) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_bitwise_and(self, a: *mut NodeBase, b: *mut GenericBitwiseAnd) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_bitwise_not(self, a: *mut NodeBase, b: *mut GenericBitwiseNot) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_bitwise_or(self, a: *mut NodeBase, b: *mut GenericBitwiseOr) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_bitwise_xor(self, a: *mut NodeBase, b: *mut GenericBitwiseXor) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_decrement(self, a: *mut NodeBase, b: *mut GenericDecrement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_divide(self, a: *mut NodeBase, b: *mut GenericDivide) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_equal(self, a: *mut NodeBase, b: *mut GenericEqual) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_exponentiate(self, a: *mut NodeBase, b: *mut GenericExponentiate) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_greater_than(self, a: *mut NodeBase, b: *mut GenericGreaterThan) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_greater_than_or_equal(
        self,
        a: *mut NodeBase,
        b: *mut GenericGreaterThanOrEqual,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_increment(self, a: *mut NodeBase, b: *mut GenericIncrement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_less_than(self, a: *mut NodeBase, b: *mut GenericLessThan) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_less_than_or_equal(self, a: *mut NodeBase, b: *mut GenericLessThanOrEqual) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_modulus(self, a: *mut NodeBase, b: *mut GenericModulus) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_multiply(self, a: *mut NodeBase, b: *mut GenericMultiply) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_negate(self, a: *mut NodeBase, b: *mut GenericNegate) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_shift_left(self, a: *mut NodeBase, b: *mut GenericShiftLeft) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_shift_right(self, a: *mut NodeBase, b: *mut GenericShiftRight) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_shift_right_logical(self, a: *mut NodeBase, b: *mut GenericShiftRightLogical) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_strict_equal(self, a: *mut NodeBase, b: *mut GenericStrictEqual) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_generic_subtract(self, a: *mut NodeBase, b: *mut GenericSubtract) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_get_continuation_preserved_embedder_data(
        self,
        a: *mut NodeBase,
        b: *mut GetContinuationPreservedEmbedderData,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_get_iterator(self, a: *mut NodeBase, b: *mut GetIterator) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_get_keyed_generic(self, a: *mut NodeBase, b: *mut GetKeyedGeneric) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_get_second_returned_value(self, a: *mut NodeBase, b: *mut GetSecondReturnedValue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_get_template_object(self, a: *mut NodeBase, b: *mut GetTemplateObject) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_handle_no_heap_writes_interrupt(
        self,
        a: *mut NodeBase,
        b: *mut HandleNoHeapWritesInterrupt,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_has_in_prototype_chain(self, a: *mut NodeBase, b: *mut HasInPrototypeChain) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_heap_constant(self, a: *mut NodeBase, b: *mut HeapConstant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_holey_float64_constant(self, a: *mut NodeBase, b: *mut HoleyFloat64Constant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_holey_float64_is_undefined_or_hole(
        self,
        a: *mut NodeBase,
        b: *mut HoleyFloat64IsUndefinedOrHole,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_holey_float64_to_tagged(self, a: *mut NodeBase, b: *mut HoleyFloat64ToTagged) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_identity(self, a: *mut NodeBase, b: *mut Identity) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_initial_value(self, a: *mut NodeBase, b: *mut InitialValue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_inlined_allocation(self, a: *mut NodeBase, b: *mut InlinedAllocation) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_abs_with_overflow(self, a: *mut NodeBase, b: *mut Int32AbsWithOverflow) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_add(self, a: *mut NodeBase, b: *mut Int32Add) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_add_with_overflow(self, a: *mut NodeBase, b: *mut Int32AddWithOverflow) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_bitwise_and(self, a: *mut NodeBase, b: *mut Int32BitwiseAnd) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_bitwise_not(self, a: *mut NodeBase, b: *mut Int32BitwiseNot) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_bitwise_or(self, a: *mut NodeBase, b: *mut Int32BitwiseOr) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_bitwise_xor(self, a: *mut NodeBase, b: *mut Int32BitwiseXor) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_compare(self, a: *mut NodeBase, b: *mut Int32Compare) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_constant(self, a: *mut NodeBase, b: *mut Int32Constant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_int32_count_leading_zeros(self, a: *mut NodeBase, b: *mut Int32CountLeadingZeros) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_decrement(self, a: *mut NodeBase, b: *mut Int32Decrement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_decrement_with_overflow(
        self,
        a: *mut NodeBase,
        b: *mut Int32DecrementWithOverflow,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_divide(self, a: *mut NodeBase, b: *mut Int32Divide) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_divide_with_overflow(self, a: *mut NodeBase, b: *mut Int32DivideWithOverflow) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_increment(self, a: *mut NodeBase, b: *mut Int32Increment) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_increment_with_overflow(
        self,
        a: *mut NodeBase,
        b: *mut Int32IncrementWithOverflow,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_modulus_with_overflow(self, a: *mut NodeBase, b: *mut Int32ModulusWithOverflow) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_multiply(self, a: *mut NodeBase, b: *mut Int32Multiply) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_multiply_overflown_bits(
        self,
        a: *mut NodeBase,
        b: *mut Int32MultiplyOverflownBits,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_multiply_with_overflow(self, a: *mut NodeBase, b: *mut Int32MultiplyWithOverflow) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_negate_with_overflow(self, a: *mut NodeBase, b: *mut Int32NegateWithOverflow) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_shift_left(self, a: *mut NodeBase, b: *mut Int32ShiftLeft) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_shift_right(self, a: *mut NodeBase, b: *mut Int32ShiftRight) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_shift_right_logical(self, a: *mut NodeBase, b: *mut Int32ShiftRightLogical) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_subtract(self, a: *mut NodeBase, b: *mut Int32Subtract) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_subtract_with_overflow(self, a: *mut NodeBase, b: *mut Int32SubtractWithOverflow) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_to_boolean(self, a: *mut NodeBase, b: *mut Int32ToBoolean) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_to_number(self, a: *mut NodeBase, b: *mut Int32ToNumber) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_to_string(self, a: *mut NodeBase, b: *mut Int32ToString) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int32_to_uint8_clamped(self, a: *mut NodeBase, b: *mut Int32ToUint8Clamped) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int_ptr_constant(self, a: *mut NodeBase, b: *mut IntPtrConstant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int_ptr_to_boolean(self, a: *mut NodeBase, b: *mut IntPtrToBoolean) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_int_ptr_to_number(self, a: *mut NodeBase, b: *mut IntPtrToNumber) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_jump(self, a: *mut NodeBase, b: *mut Jump) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_jump_loop(self, a: *mut NodeBase, b: *mut JumpLoop) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_load_context_slot(self, a: *mut NodeBase, b: *mut LoadContextSlot) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_load_context_slot_no_cells(self, a: *mut NodeBase, b: *mut LoadContextSlotNoCells) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_load_data_view_byte_length(self, a: *mut NodeBase, b: *mut LoadDataViewByteLength) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_load_data_view_data_pointer(self, a: *mut NodeBase, b: *mut LoadDataViewDataPointer) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_load_dictionary_field(self, a: *mut NodeBase, b: *mut LoadDictionaryField) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_load_double_constant_typed_array_element(
        self,
        a: *mut NodeBase,
        b: *mut LoadDoubleConstantTypedArrayElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_load_double_data_view_element(
        self,
        a: *mut NodeBase,
        b: *mut LoadDoubleDataViewElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_load_double_typed_array_element(
        self,
        a: *mut NodeBase,
        b: *mut LoadDoubleTypedArrayElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_load_enum_cache_length(self, a: *mut NodeBase, b: *mut LoadEnumCacheLength) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_load_fixed_array_element(self, a: *mut NodeBase, b: *mut LoadFixedArrayElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_load_fixed_double_array_element(
        self,
        a: *mut NodeBase,
        b: *mut LoadFixedDoubleArrayElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_load_float64(self, a: *mut NodeBase, b: *mut LoadFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_load_global(self, a: *mut NodeBase, b: *mut LoadGlobal) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_load_holey_fixed_double_array_element(
        self,
        a: *mut NodeBase,
        b: *mut LoadHoleyFixedDoubleArrayElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_load_int32(self, a: *mut NodeBase, b: *mut LoadInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_load_int32_data_view_element(self, a: *mut NodeBase, b: *mut LoadInt32DataViewElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_load_named_from_super_generic(
        self,
        a: *mut NodeBase,
        b: *mut LoadNamedFromSuperGeneric,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_load_named_generic(self, a: *mut NodeBase, b: *mut LoadNamedGeneric) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_load_signed_int_constant_typed_array_element(
        self,
        a: *mut NodeBase,
        b: *mut LoadSignedIntConstantTypedArrayElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_load_signed_int_typed_array_element(
        self,
        a: *mut NodeBase,
        b: *mut LoadSignedIntTypedArrayElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_load_tagged_field(self, a: *mut NodeBase, b: *mut LoadTaggedField) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_load_tagged_field_by_field_index(
        self,
        a: *mut NodeBase,
        b: *mut LoadTaggedFieldByFieldIndex,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_load_typed_array_length(self, a: *mut NodeBase, b: *mut LoadTypedArrayLength) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_load_uint32_data_view_element(
        self,
        a: *mut NodeBase,
        b: *mut LoadUint32DataViewElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_load_unsigned_int_constant_typed_array_element(
        self,
        a: *mut NodeBase,
        b: *mut LoadUnsignedIntConstantTypedArrayElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_load_unsigned_int_typed_array_element(
        self,
        a: *mut NodeBase,
        b: *mut LoadUnsignedIntTypedArrayElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_logical_not(self, a: *mut NodeBase, b: *mut LogicalNot) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_major_gc_for_compiler_testing(
        self,
        a: *mut NodeBase,
        b: *mut MajorGCForCompilerTesting,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_map_prototype_get(self, a: *mut NodeBase, b: *mut MapPrototypeGet) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_map_prototype_get_int32_key(self, a: *mut NodeBase, b: *mut MapPrototypeGetInt32Key) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_maybe_grow_fast_elements(self, a: *mut NodeBase, b: *mut MaybeGrowFastElements) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_migrate_map_if_needed(self, a: *mut NodeBase, b: *mut MigrateMapIfNeeded) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_new_cons_string(self, a: *mut NodeBase, b: *mut NewConsString) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_number_to_string(self, a: *mut NodeBase, b: *mut NumberToString) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_object_is_array(self, a: *mut NodeBase, b: *mut ObjectIsArray) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_phi(self, a: *mut NodeBase, b: *mut Phi) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_process_wasm_argument(self, a: *mut NodeBase, b: *mut ProcessWasmArgument) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_reduce_interrupt_budget_for_loop(
        self,
        a: *mut NodeBase,
        b: *mut ReduceInterruptBudgetForLoop,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_reduce_interrupt_budget_for_return(
        self,
        a: *mut NodeBase,
        b: *mut ReduceInterruptBudgetForReturn,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_register_input(self, a: *mut NodeBase, b: *mut RegisterInput) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_rest_length(self, a: *mut NodeBase, b: *mut RestLength) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_retain(self, a: *mut NodeBase, b: *mut Retain) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_return(self, a: *mut NodeBase, b: *mut Return) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_returned_value(self, a: *mut NodeBase, b: *mut ReturnedValue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base
    }

    #[inline]
    pub unsafe fn call_root_constant(self, a: *mut NodeBase, b: *mut RootConstant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_set_continuation_preserved_embedder_data(
        self,
        a: *mut NodeBase,
        b: *mut SetContinuationPreservedEmbedderData,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_set_keyed_generic(self, a: *mut NodeBase, b: *mut SetKeyedGeneric) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_set_named_generic(self, a: *mut NodeBase, b: *mut SetNamedGeneric) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_set_pending_message(self, a: *mut NodeBase, b: *mut SetPendingMessage) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_set_prototype_has(self, a: *mut NodeBase, b: *mut SetPrototypeHas) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_smi_constant(self, a: *mut NodeBase, b: *mut SmiConstant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_smi_to_string(self, a: *mut NodeBase, b: *mut SmiToString) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_context_slot_with_write_barrier(
        self,
        a: *mut NodeBase,
        b: *mut StoreContextSlotWithWriteBarrier,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_double_constant_typed_array_element(
        self,
        a: *mut NodeBase,
        b: *mut StoreDoubleConstantTypedArrayElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_double_data_view_element(
        self,
        a: *mut NodeBase,
        b: *mut StoreDoubleDataViewElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_double_typed_array_element(
        self,
        a: *mut NodeBase,
        b: *mut StoreDoubleTypedArrayElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_fixed_array_element_no_write_barrier(
        self,
        a: *mut NodeBase,
        b: *mut StoreFixedArrayElementNoWriteBarrier,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_fixed_array_element_with_write_barrier(
        self,
        a: *mut NodeBase,
        b: *mut StoreFixedArrayElementWithWriteBarrier,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_fixed_double_array_element(
        self,
        a: *mut NodeBase,
        b: *mut StoreFixedDoubleArrayElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_fixed_double_array_hole(
        self,
        a: *mut NodeBase,
        b: *mut StoreFixedDoubleArrayHole,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_fixed_holey_double_array_element(
        self,
        a: *mut NodeBase,
        b: *mut StoreFixedHoleyDoubleArrayElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_float64(self, a: *mut NodeBase, b: *mut StoreFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_float64_context_cell(self, a: *mut NodeBase, b: *mut StoreFloat64ContextCell) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_global(self, a: *mut NodeBase, b: *mut StoreGlobal) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_in_array_literal_generic(
        self,
        a: *mut NodeBase,
        b: *mut StoreInArrayLiteralGeneric,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_int32(self, a: *mut NodeBase, b: *mut StoreInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_int32_context_cell(self, a: *mut NodeBase, b: *mut StoreInt32ContextCell) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_int32_data_view_element(
        self,
        a: *mut NodeBase,
        b: *mut StoreInt32DataViewElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_int_constant_typed_array_element(
        self,
        a: *mut NodeBase,
        b: *mut StoreIntConstantTypedArrayElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_int_typed_array_element(
        self,
        a: *mut NodeBase,
        b: *mut StoreIntTypedArrayElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_map(self, a: *mut NodeBase, b: *mut StoreMap) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_smi_context_cell(self, a: *mut NodeBase, b: *mut StoreSmiContextCell) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_tagged_field_no_write_barrier(
        self,
        a: *mut NodeBase,
        b: *mut StoreTaggedFieldNoWriteBarrier,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_tagged_field_with_write_barrier(
        self,
        a: *mut NodeBase,
        b: *mut StoreTaggedFieldWithWriteBarrier,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_store_trusted_pointer_field_with_write_barrier(
        self,
        a: *mut NodeBase,
        b: *mut StoreTrustedPointerFieldWithWriteBarrier,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_string_at(self, a: *mut NodeBase, b: *mut StringAt) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_string_concat(self, a: *mut NodeBase, b: *mut StringConcat) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_string_equal(self, a: *mut NodeBase, b: *mut StringEqual) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_string_index_of(self, a: *mut NodeBase, b: *mut StringIndexOf) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_string_length(self, a: *mut NodeBase, b: *mut StringLength) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_string_locale_compare_intl(self, a: *mut NodeBase, b: *mut StringLocaleCompareIntl) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_string_slice(self, a: *mut NodeBase, b: *mut StringSlice) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_string_substring(self, a: *mut NodeBase, b: *mut StringSubstring) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_switch(self, a: *mut NodeBase, b: *mut Switch) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_tagged_count_leading_zeros(self, a: *mut NodeBase, b: *mut TaggedCountLeadingZeros) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_tagged_equal(self, a: *mut NodeBase, b: *mut TaggedEqual) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_tagged_index_constant(self, a: *mut NodeBase, b: *mut TaggedIndexConstant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_tagged_not_equal(self, a: *mut NodeBase, b: *mut TaggedNotEqual) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_test_instance_of(self, a: *mut NodeBase, b: *mut TestInstanceOf) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_test_type_of(self, a: *mut NodeBase, b: *mut TestTypeOf) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_test_undetectable(self, a: *mut NodeBase, b: *mut TestUndetectable) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_throw(self, a: *mut NodeBase, b: *mut Throw) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_throw_if_not_callable(self, a: *mut NodeBase, b: *mut ThrowIfNotCallable) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_throw_if_not_super_constructor(
        self,
        a: *mut NodeBase,
        b: *mut ThrowIfNotSuperConstructor,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_throw_reference_error_if_tdz_hole(
        self,
        a: *mut NodeBase,
        b: *mut ThrowReferenceErrorIfTdzHole,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_throw_super_already_called_if_not_tdz_hole(
        self,
        a: *mut NodeBase,
        b: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_throw_super_not_called_if_tdz_hole(
        self,
        a: *mut NodeBase,
        b: *mut ThrowSuperNotCalledIfTdzHole,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_to_boolean(self, a: *mut NodeBase, b: *mut ToBoolean) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_to_boolean_logical_not(self, a: *mut NodeBase, b: *mut ToBooleanLogicalNot) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_to_name(self, a: *mut NodeBase, b: *mut ToName) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_to_number_or_numeric(self, a: *mut NodeBase, b: *mut ToNumberOrNumeric) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_to_object(self, a: *mut NodeBase, b: *mut ToObject) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_to_string(self, a: *mut NodeBase, b: *mut ToString) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_transition_and_store_array_element(
        self,
        a: *mut NodeBase,
        b: *mut TransitionAndStoreArrayElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_transition_elements_kind(self, a: *mut NodeBase, b: *mut TransitionElementsKind) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_transition_elements_kind_or_check_map(
        self,
        a: *mut NodeBase,
        b: *mut TransitionElementsKindOrCheckMap,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_trap(self, a: *mut NodeBase, b: *mut Trap) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_truncate_checked_number_as_safe_int_to_int32(
        self,
        a: *mut NodeBase,
        b: *mut TruncateCheckedNumberAsSafeIntToInt32,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_truncate_checked_number_or_oddball_to_int32(
        self,
        a: *mut NodeBase,
        b: *mut TruncateCheckedNumberOrOddballToInt32,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_truncate_float64_as_safe_int_to_int32(
        self,
        a: *mut NodeBase,
        b: *mut TruncateFloat64AsSafeIntToInt32,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_truncate_float64_to_int32(self, a: *mut NodeBase, b: *mut TruncateFloat64ToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_truncate_holey_float64_as_safe_int_to_int32(
        self,
        a: *mut NodeBase,
        b: *mut TruncateHoleyFloat64AsSafeIntToInt32,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_truncate_holey_float64_to_int32(
        self,
        a: *mut NodeBase,
        b: *mut TruncateHoleyFloat64ToInt32,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_truncate_uint32_to_int32(self, a: *mut NodeBase, b: *mut TruncateUint32ToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_truncate_unsafe_number_as_safe_int_to_int32(
        self,
        a: *mut NodeBase,
        b: *mut TruncateUnsafeNumberAsSafeIntToInt32,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_truncate_unsafe_number_or_oddball_to_int32(
        self,
        a: *mut NodeBase,
        b: *mut TruncateUnsafeNumberOrOddballToInt32,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_trusted_constant(self, a: *mut NodeBase, b: *mut TrustedConstant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_turbofan_static_assert(self, a: *mut NodeBase, b: *mut TurbofanStaticAssert) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_uint32_constant(self, a: *mut NodeBase, b: *mut Uint32Constant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_uint32_to_number(self, a: *mut NodeBase, b: *mut Uint32ToNumber) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_uint32_to_uint8_clamped(self, a: *mut NodeBase, b: *mut Uint32ToUint8Clamped) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_unsafe_float64_to_holey_float64(
        self,
        a: *mut NodeBase,
        b: *mut UnsafeFloat64ToHoleyFloat64,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_unsafe_float64_to_int32(self, a: *mut NodeBase, b: *mut UnsafeFloat64ToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_unsafe_holey_float64_to_float64(
        self,
        a: *mut NodeBase,
        b: *mut UnsafeHoleyFloat64ToFloat64,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_unsafe_holey_float64_to_int32(
        self,
        a: *mut NodeBase,
        b: *mut UnsafeHoleyFloat64ToInt32,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_unsafe_int32_to_uint32(self, a: *mut NodeBase, b: *mut UnsafeInt32ToUint32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_unsafe_number_or_oddball_to_float64(
        self,
        a: *mut NodeBase,
        b: *mut UnsafeNumberOrOddballToFloat64,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_unsafe_number_or_oddball_to_holey_float64(
        self,
        a: *mut NodeBase,
        b: *mut UnsafeNumberOrOddballToHoleyFloat64,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_unsafe_number_to_float64(self, a: *mut NodeBase, b: *mut UnsafeNumberToFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_unsafe_smi_tag_float64(self, a: *mut NodeBase, b: *mut UnsafeSmiTagFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_unsafe_smi_tag_holey_float64(self, a: *mut NodeBase, b: *mut UnsafeSmiTagHoleyFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_unsafe_smi_tag_int32(self, a: *mut NodeBase, b: *mut UnsafeSmiTagInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_unsafe_smi_tag_int_ptr(self, a: *mut NodeBase, b: *mut UnsafeSmiTagIntPtr) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_unsafe_smi_tag_uint32(self, a: *mut NodeBase, b: *mut UnsafeSmiTagUint32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_unsafe_smi_untag(self, a: *mut NodeBase, b: *mut UnsafeSmiUntag) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_unwrap_string_wrapper(self, a: *mut NodeBase, b: *mut UnwrapStringWrapper) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_update_js_array_length(self, a: *mut NodeBase, b: *mut UpdateJSArrayLength) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_weak_map_prototype_get(self, a: *mut NodeBase, b: *mut WeakMapPrototypeGet) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }
}
