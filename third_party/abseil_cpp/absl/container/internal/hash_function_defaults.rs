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

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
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
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashWithSeed, Hash_string_view};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringHash {
    pub _empty: u8,
}

impl StringHash {
    #[inline]
    pub unsafe fn hash_with_seed(self, v: basic_string_view<i8, char_traits_i8>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_Hash_string_view_string_view(
            Hash_string_view { _empty: 0, _of: std::marker::PhantomData },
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
        lhs: basic_string_view<i8, char_traits_i8>,
        rhs: basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        op_eq_i8_char_traits_i8_1(lhs, rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEq_Hash<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> HashEq_Hash<*const T> {
    #[inline]
    pub unsafe fn container_internal_hash_with_seed_T_usize_const_191_f0b89(self, ptr: *const T, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<T>(
            Hash::<*const T> { _empty: 0, _of: std::marker::PhantomData },
            ptr,
            seed,
        )
    }
}

impl<T: Copy> HashEq_Hash<T> {
    #[inline]
    pub unsafe fn container_internal_hash_with_seed_T_usize_const_191_694b7<U: Copy>(
        self,
        ptr: *mut U,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<U>(
            Hash::<*const U> { _empty: 0, _of: std::marker::PhantomData },
            ptr,
            seed,
        )
    }
}

impl HashEq_Hash<*mut Isolate> {
    #[inline]
    pub unsafe fn hash_with_seed_mutrtcvoid(self, ptr: *const *mut rt::c_void, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<Isolate>(
            Hash::<*const Isolate> { _empty: 0, _of: std::marker::PhantomData },
            std::ptr::null::<Isolate>(),
            seed,
        )
    }
}

impl HashEq_Hash<*mut NodeBase> {
    #[inline]
    pub unsafe fn hash_with_seed_Abort_ptr(self, ptr: *mut Abort, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_AllocateElementsArray_ptr(
        self,
        ptr: *mut AllocateElementsArray,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_AllocationBlock_ptr(self, ptr: *mut AllocationBlock, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ArgumentsElements_ptr(self, ptr: *mut ArgumentsElements, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ArgumentsLength_ptr(self, ptr: *mut ArgumentsLength, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_AssertEscapeAnalysisElided_ptr(
        self,
        ptr: *mut AssertEscapeAnalysisElided,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_AssertInt32_ptr(self, ptr: *mut AssertInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_AssertPeeled_ptr(self, ptr: *mut AssertPeeled, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_AssertRangeFloat64_ptr(self, ptr: *mut AssertRangeFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_AssertRangeInt32_ptr(self, ptr: *mut AssertRangeInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_AssumeMap_ptr(self, ptr: *mut AssumeMap, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_AssumeType_ptr(self, ptr: *mut AssumeType, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_BigIntBinaryOperation_ptr(
        self,
        ptr: *mut BigIntBinaryOperation,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_BigIntCompare_ptr(self, ptr: *mut BigIntCompare, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_BigIntNegate_ptr(self, ptr: *mut BigIntNegate, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_BranchIfFloat64Compare_ptr(
        self,
        ptr: *mut BranchIfFloat64Compare,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_BranchIfFloat64IsHole_ptr(
        self,
        ptr: *mut BranchIfFloat64IsHole,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_59df(self, ptr: *mut BranchIfFloat64IsUndefinedOrHole, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_BranchIfFloat64ToBooleanTrue_ptr(
        self,
        ptr: *mut BranchIfFloat64ToBooleanTrue,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_be1d(self, ptr: *mut BranchIfHoleyFloat64ToBooleanTrue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_7edf(self, ptr: *mut BranchIfInt32BitwiseAndNonZero, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_BranchIfInt32Compare_ptr(self, ptr: *mut BranchIfInt32Compare, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_BranchIfInt32ToBooleanTrue_ptr(
        self,
        ptr: *mut BranchIfInt32ToBooleanTrue,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_BranchIfIntPtrToBooleanTrue_ptr(
        self,
        ptr: *mut BranchIfIntPtrToBooleanTrue,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_BranchIfJSReceiver_ptr(self, ptr: *mut BranchIfJSReceiver, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_BranchIfReferenceEqual_ptr(
        self,
        ptr: *mut BranchIfReferenceEqual,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_BranchIfRootConstant_ptr(self, ptr: *mut BranchIfRootConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_BranchIfSmi_ptr(self, ptr: *mut BranchIfSmi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_BranchIfToBooleanTrue_ptr(
        self,
        ptr: *mut BranchIfToBooleanTrue,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_BranchIfTypedArrayBounds_ptr(
        self,
        ptr: *mut BranchIfTypedArrayBounds,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_BranchIfUint32Compare_ptr(
        self,
        ptr: *mut BranchIfUint32Compare,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_BranchIfUndefinedOrNull_ptr(
        self,
        ptr: *mut BranchIfUndefinedOrNull,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_BranchIfUndetectable_ptr(self, ptr: *mut BranchIfUndetectable, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_BuiltinStringFromCharCode_ptr(
        self,
        ptr: *mut BuiltinStringFromCharCode,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_4c28(
        self,
        ptr: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Call_ptr(self, ptr: *mut Call, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CallBuiltin_ptr(self, ptr: *mut CallBuiltin, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CallForwardVarargs_ptr(self, ptr: *mut CallForwardVarargs, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CallKnownApiFunction_ptr(self, ptr: *mut CallKnownApiFunction, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CallKnownBuiltin_ptr(self, ptr: *mut CallKnownBuiltin, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CallKnownJSFunction_ptr(self, ptr: *mut CallKnownJSFunction, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CallRuntime_ptr(self, ptr: *mut CallRuntime, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CallSelf_ptr(self, ptr: *mut CallSelf, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CallWithArrayLike_ptr(self, ptr: *mut CallWithArrayLike, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CallWithSpread_ptr(self, ptr: *mut CallWithSpread, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ChangeFloat64ToHoleyFloat64_ptr(
        self,
        ptr: *mut ChangeFloat64ToHoleyFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ChangeInt32ToFloat64_ptr(self, ptr: *mut ChangeInt32ToFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ChangeInt32ToHoleyFloat64_ptr(
        self,
        ptr: *mut ChangeInt32ToHoleyFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ChangeIntPtrToFloat64_ptr(
        self,
        ptr: *mut ChangeIntPtrToFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ChangeUint32ToFloat64_ptr(
        self,
        ptr: *mut ChangeUint32ToFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ChangeUint32ToHoleyFloat64_ptr(
        self,
        ptr: *mut ChangeUint32ToHoleyFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckCacheIndicesNotCleared_ptr(
        self,
        ptr: *mut CheckCacheIndicesNotCleared,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckConstructResult_ptr(self, ptr: *mut CheckConstructResult, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckDerivedConstructResult_ptr(
        self,
        ptr: *mut CheckDerivedConstructResult,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckDetectableCallable_ptr(
        self,
        ptr: *mut CheckDetectableCallable,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckDynamicValue_ptr(self, ptr: *mut CheckDynamicValue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckFloat64IsSmi_ptr(self, ptr: *mut CheckFloat64IsSmi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckFloat64SameValue_ptr(
        self,
        ptr: *mut CheckFloat64SameValue,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckHeapObject_ptr(self, ptr: *mut CheckHeapObject, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckHoleyFloat64IsSmi_ptr(
        self,
        ptr: *mut CheckHoleyFloat64IsSmi,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_e578(self, ptr: *mut CheckHoleyFloat64NotHoleOrUndefined, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckHomomorphicMap_ptr(self, ptr: *mut CheckHomomorphicMap, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckInstanceType_ptr(self, ptr: *mut CheckInstanceType, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckInt32Condition_ptr(self, ptr: *mut CheckInt32Condition, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckInt32IsSmi_ptr(self, ptr: *mut CheckInt32IsSmi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckIntPtrIsSmi_ptr(self, ptr: *mut CheckIntPtrIsSmi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckJSDataViewBounds_ptr(
        self,
        ptr: *mut CheckJSDataViewBounds,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_008e(self, ptr: *mut CheckJSReceiverOrNullOrUndefined, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckMaglevType_ptr(self, ptr: *mut CheckMaglevType, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckMaps_ptr(self, ptr: *mut CheckMaps, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_bdaf(self, ptr: *mut CheckMapsWithAlreadyLoadedMap, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckMapsWithMigration_ptr(
        self,
        ptr: *mut CheckMapsWithMigration,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_1648(self, ptr: *mut CheckMapsWithMigrationAndDeopt, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckNotHole_ptr(self, ptr: *mut CheckNotHole, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckNotUndefined_ptr(self, ptr: *mut CheckNotUndefined, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckNumber_ptr(self, ptr: *mut CheckNumber, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckSmi_ptr(self, ptr: *mut CheckSmi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckString_ptr(self, ptr: *mut CheckString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckStringOrOddball_ptr(self, ptr: *mut CheckStringOrOddball, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckStringOrStringWrapper_ptr(
        self,
        ptr: *mut CheckStringOrStringWrapper,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckSymbol_ptr(self, ptr: *mut CheckSymbol, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckTypedArrayBounds_ptr(
        self,
        ptr: *mut CheckTypedArrayBounds,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckTypedArrayValid_ptr(self, ptr: *mut CheckTypedArrayValid, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckUint32IsSmi_ptr(self, ptr: *mut CheckUint32IsSmi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckValue_ptr(self, ptr: *mut CheckValue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckValueEqualsInt32_ptr(
        self,
        ptr: *mut CheckValueEqualsInt32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckValueEqualsString_ptr(
        self,
        ptr: *mut CheckValueEqualsString,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedFloat64ToInt32_ptr(
        self,
        ptr: *mut CheckedFloat64ToInt32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_aaf0(self, ptr: *mut CheckedFloat64ToSmiSizedInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedFloat64ToUint32_ptr(
        self,
        ptr: *mut CheckedFloat64ToUint32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedHoleyFloat64ToFloat64_ptr(
        self,
        ptr: *mut CheckedHoleyFloat64ToFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedHoleyFloat64ToInt32_ptr(
        self,
        ptr: *mut CheckedHoleyFloat64ToInt32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_f718(self, ptr: *mut CheckedHoleyFloat64ToSmiSizedInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedHoleyFloat64ToUint32_ptr(
        self,
        ptr: *mut CheckedHoleyFloat64ToUint32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedInt32ToUint32_ptr(self, ptr: *mut CheckedInt32ToUint32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedIntPtrToInt32_ptr(self, ptr: *mut CheckedIntPtrToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedIntPtrToUint32_ptr(
        self,
        ptr: *mut CheckedIntPtrToUint32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedInternalizedString_ptr(
        self,
        ptr: *mut CheckedInternalizedString,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_5249(self, ptr: *mut CheckedNumberOrOddballToFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_21cf(self, ptr: *mut CheckedNumberOrOddballToHoleyFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_a9ef(self, ptr: *mut CheckedNumberOrOddballToUint8Clamped, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedNumberToFloat64_ptr(
        self,
        ptr: *mut CheckedNumberToFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedNumberToInt32_ptr(self, ptr: *mut CheckedNumberToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedObjectToIndex_ptr(self, ptr: *mut CheckedObjectToIndex, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedSmiDecrement_ptr(self, ptr: *mut CheckedSmiDecrement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedSmiIncrement_ptr(self, ptr: *mut CheckedSmiIncrement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedSmiSizedInt32_ptr(self, ptr: *mut CheckedSmiSizedInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedSmiTagFloat64_ptr(self, ptr: *mut CheckedSmiTagFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedSmiTagHoleyFloat64_ptr(
        self,
        ptr: *mut CheckedSmiTagHoleyFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedSmiTagInt32_ptr(self, ptr: *mut CheckedSmiTagInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedSmiTagIntPtr_ptr(self, ptr: *mut CheckedSmiTagIntPtr, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedSmiTagUint32_ptr(self, ptr: *mut CheckedSmiTagUint32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedSmiUntag_ptr(self, ptr: *mut CheckedSmiUntag, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckedUint32ToInt32_ptr(self, ptr: *mut CheckedUint32ToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CheckpointedJump_ptr(self, ptr: *mut CheckpointedJump, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ConsStringMap_ptr(self, ptr: *mut ConsStringMap, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ConstantGapMove_ptr(self, ptr: *mut ConstantGapMove, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Construct_ptr(self, ptr: *mut Construct, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ConstructForwardVarargs_ptr(
        self,
        ptr: *mut ConstructForwardVarargs,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ConstructWithSpread_ptr(self, ptr: *mut ConstructWithSpread, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ConvertHoleToUndefined_ptr(
        self,
        ptr: *mut ConvertHoleToUndefined,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ConvertReceiver_ptr(self, ptr: *mut ConvertReceiver, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CreateArrayLiteral_ptr(self, ptr: *mut CreateArrayLiteral, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CreateClosure_ptr(self, ptr: *mut CreateClosure, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CreateFastArrayElements_ptr(
        self,
        ptr: *mut CreateFastArrayElements,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CreateFunctionContext_ptr(
        self,
        ptr: *mut CreateFunctionContext,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CreateObjectLiteral_ptr(self, ptr: *mut CreateObjectLiteral, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CreateRegExpLiteral_ptr(self, ptr: *mut CreateRegExpLiteral, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CreateShallowArrayLiteral_ptr(
        self,
        ptr: *mut CreateShallowArrayLiteral,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_CreateShallowObjectLiteral_ptr(
        self,
        ptr: *mut CreateShallowObjectLiteral,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Dead_ptr(self, ptr: *mut Dead, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_DeadValue_ptr(self, ptr: *mut DeadValue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_DebugBreak_ptr(self, ptr: *mut DebugBreak, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_DefineKeyedOwnGeneric_ptr(
        self,
        ptr: *mut DefineKeyedOwnGeneric,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_DefineNamedOwnGeneric_ptr(
        self,
        ptr: *mut DefineNamedOwnGeneric,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_DeleteProperty_ptr(self, ptr: *mut DeleteProperty, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Deopt_ptr(self, ptr: *mut Deopt, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_EnsureWritableFastElements_ptr(
        self,
        ptr: *mut EnsureWritableFastElements,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ExtendPropertiesBackingStore_ptr(
        self,
        ptr: *mut ExtendPropertiesBackingStore,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_FastCreateClosure_ptr(self, ptr: *mut FastCreateClosure, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64Abs_ptr(self, ptr: *mut Float64Abs, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64Add_ptr(self, ptr: *mut Float64Add, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64Compare_ptr(self, ptr: *mut Float64Compare, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64Constant_ptr(self, ptr: *mut Float64Constant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64CountLeadingZeros_ptr(
        self,
        ptr: *mut Float64CountLeadingZeros,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64Divide_ptr(self, ptr: *mut Float64Divide, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64Exponentiate_ptr(self, ptr: *mut Float64Exponentiate, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64Ieee754Binary_ptr(self, ptr: *mut Float64Ieee754Binary, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64Ieee754Unary_ptr(self, ptr: *mut Float64Ieee754Unary, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64Max_ptr(self, ptr: *mut Float64Max, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64Min_ptr(self, ptr: *mut Float64Min, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64Modulus_ptr(self, ptr: *mut Float64Modulus, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64Multiply_ptr(self, ptr: *mut Float64Multiply, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64Negate_ptr(self, ptr: *mut Float64Negate, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64Round_ptr(self, ptr: *mut Float64Round, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64RoundToFloat32_ptr(
        self,
        ptr: *mut Float64RoundToFloat32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64SameValue_ptr(self, ptr: *mut Float64SameValue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64SpeculateSafeAdd_ptr(
        self,
        ptr: *mut Float64SpeculateSafeAdd,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64Sqrt_ptr(self, ptr: *mut Float64Sqrt, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64Subtract_ptr(self, ptr: *mut Float64Subtract, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64ToBoolean_ptr(self, ptr: *mut Float64ToBoolean, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64ToSilencedFloat64_ptr(
        self,
        ptr: *mut Float64ToSilencedFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64ToString_ptr(self, ptr: *mut Float64ToString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64ToTagged_ptr(self, ptr: *mut Float64ToTagged, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Float64ToUint8Clamped_ptr(
        self,
        ptr: *mut Float64ToUint8Clamped,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ForInNext_ptr(self, ptr: *mut ForInNext, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ForInPrepare_ptr(self, ptr: *mut ForInPrepare, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_FulfillPromise_ptr(self, ptr: *mut FulfillPromise, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_FunctionEntryStackCheck_ptr(
        self,
        ptr: *mut FunctionEntryStackCheck,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GapMove_ptr(self, ptr: *mut GapMove, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GeneratorRestoreRegister_ptr(
        self,
        ptr: *mut GeneratorRestoreRegister,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GeneratorStore_ptr(self, ptr: *mut GeneratorStore, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericAdd_ptr(self, ptr: *mut GenericAdd, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericBitwiseAnd_ptr(self, ptr: *mut GenericBitwiseAnd, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericBitwiseNot_ptr(self, ptr: *mut GenericBitwiseNot, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericBitwiseOr_ptr(self, ptr: *mut GenericBitwiseOr, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericBitwiseXor_ptr(self, ptr: *mut GenericBitwiseXor, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericDecrement_ptr(self, ptr: *mut GenericDecrement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericDivide_ptr(self, ptr: *mut GenericDivide, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericEqual_ptr(self, ptr: *mut GenericEqual, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericExponentiate_ptr(self, ptr: *mut GenericExponentiate, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericGreaterThan_ptr(self, ptr: *mut GenericGreaterThan, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericGreaterThanOrEqual_ptr(
        self,
        ptr: *mut GenericGreaterThanOrEqual,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericIncrement_ptr(self, ptr: *mut GenericIncrement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericLessThan_ptr(self, ptr: *mut GenericLessThan, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericLessThanOrEqual_ptr(
        self,
        ptr: *mut GenericLessThanOrEqual,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericModulus_ptr(self, ptr: *mut GenericModulus, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericMultiply_ptr(self, ptr: *mut GenericMultiply, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericNegate_ptr(self, ptr: *mut GenericNegate, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericShiftLeft_ptr(self, ptr: *mut GenericShiftLeft, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericShiftRight_ptr(self, ptr: *mut GenericShiftRight, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericShiftRightLogical_ptr(
        self,
        ptr: *mut GenericShiftRightLogical,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericStrictEqual_ptr(self, ptr: *mut GenericStrictEqual, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GenericSubtract_ptr(self, ptr: *mut GenericSubtract, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_9e2b(self, ptr: *mut GetContinuationPreservedEmbedderData, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GetIterator_ptr(self, ptr: *mut GetIterator, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GetKeyedGeneric_ptr(self, ptr: *mut GetKeyedGeneric, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GetSecondReturnedValue_ptr(
        self,
        ptr: *mut GetSecondReturnedValue,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_GetTemplateObject_ptr(self, ptr: *mut GetTemplateObject, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_HandleNoHeapWritesInterrupt_ptr(
        self,
        ptr: *mut HandleNoHeapWritesInterrupt,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_HasInPrototypeChain_ptr(self, ptr: *mut HasInPrototypeChain, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_HeapConstant_ptr(self, ptr: *mut HeapConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_HoleyFloat64Constant_ptr(self, ptr: *mut HoleyFloat64Constant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_9823(self, ptr: *mut HoleyFloat64IsUndefinedOrHole, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_HoleyFloat64ToTagged_ptr(self, ptr: *mut HoleyFloat64ToTagged, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Identity_ptr(self, ptr: *mut Identity, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_InitialValue_ptr(self, ptr: *mut InitialValue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_InlinedAllocation_ptr(self, ptr: *mut InlinedAllocation, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32AbsWithOverflow_ptr(self, ptr: *mut Int32AbsWithOverflow, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32Add_ptr(self, ptr: *mut Int32Add, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32AddWithOverflow_ptr(self, ptr: *mut Int32AddWithOverflow, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32BitwiseAnd_ptr(self, ptr: *mut Int32BitwiseAnd, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32BitwiseNot_ptr(self, ptr: *mut Int32BitwiseNot, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32BitwiseOr_ptr(self, ptr: *mut Int32BitwiseOr, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32BitwiseXor_ptr(self, ptr: *mut Int32BitwiseXor, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32Compare_ptr(self, ptr: *mut Int32Compare, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32Constant_ptr(self, ptr: *mut Int32Constant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32CountLeadingZeros_ptr(
        self,
        ptr: *mut Int32CountLeadingZeros,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32Decrement_ptr(self, ptr: *mut Int32Decrement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32DecrementWithOverflow_ptr(
        self,
        ptr: *mut Int32DecrementWithOverflow,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32Divide_ptr(self, ptr: *mut Int32Divide, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32DivideWithOverflow_ptr(
        self,
        ptr: *mut Int32DivideWithOverflow,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32Increment_ptr(self, ptr: *mut Int32Increment, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32IncrementWithOverflow_ptr(
        self,
        ptr: *mut Int32IncrementWithOverflow,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32ModulusWithOverflow_ptr(
        self,
        ptr: *mut Int32ModulusWithOverflow,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32Multiply_ptr(self, ptr: *mut Int32Multiply, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32MultiplyOverflownBits_ptr(
        self,
        ptr: *mut Int32MultiplyOverflownBits,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32MultiplyWithOverflow_ptr(
        self,
        ptr: *mut Int32MultiplyWithOverflow,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32NegateWithOverflow_ptr(
        self,
        ptr: *mut Int32NegateWithOverflow,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32ShiftLeft_ptr(self, ptr: *mut Int32ShiftLeft, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32ShiftRight_ptr(self, ptr: *mut Int32ShiftRight, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32ShiftRightLogical_ptr(
        self,
        ptr: *mut Int32ShiftRightLogical,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32Subtract_ptr(self, ptr: *mut Int32Subtract, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32SubtractWithOverflow_ptr(
        self,
        ptr: *mut Int32SubtractWithOverflow,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32ToBoolean_ptr(self, ptr: *mut Int32ToBoolean, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32ToNumber_ptr(self, ptr: *mut Int32ToNumber, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32ToString_ptr(self, ptr: *mut Int32ToString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Int32ToUint8Clamped_ptr(self, ptr: *mut Int32ToUint8Clamped, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_IntPtrConstant_ptr(self, ptr: *mut IntPtrConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_IntPtrToBoolean_ptr(self, ptr: *mut IntPtrToBoolean, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_IntPtrToNumber_ptr(self, ptr: *mut IntPtrToNumber, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Jump_ptr(self, ptr: *mut Jump, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_JumpLoop_ptr(self, ptr: *mut JumpLoop, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LoadContextSlot_ptr(self, ptr: *mut LoadContextSlot, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LoadContextSlotNoCells_ptr(
        self,
        ptr: *mut LoadContextSlotNoCells,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LoadDataViewByteLength_ptr(
        self,
        ptr: *mut LoadDataViewByteLength,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LoadDataViewDataPointer_ptr(
        self,
        ptr: *mut LoadDataViewDataPointer,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LoadDictionaryField_ptr(self, ptr: *mut LoadDictionaryField, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_1b88(self, ptr: *mut LoadDoubleConstantTypedArrayElement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LoadDoubleDataViewElement_ptr(
        self,
        ptr: *mut LoadDoubleDataViewElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LoadDoubleTypedArrayElement_ptr(
        self,
        ptr: *mut LoadDoubleTypedArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LoadEnumCacheLength_ptr(self, ptr: *mut LoadEnumCacheLength, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LoadFixedArrayElement_ptr(
        self,
        ptr: *mut LoadFixedArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LoadFixedDoubleArrayElement_ptr(
        self,
        ptr: *mut LoadFixedDoubleArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LoadFloat64_ptr(self, ptr: *mut LoadFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LoadGlobal_ptr(self, ptr: *mut LoadGlobal, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_8127(self, ptr: *mut LoadHoleyFixedDoubleArrayElement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LoadInt32_ptr(self, ptr: *mut LoadInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LoadInt32DataViewElement_ptr(
        self,
        ptr: *mut LoadInt32DataViewElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LoadNamedFromSuperGeneric_ptr(
        self,
        ptr: *mut LoadNamedFromSuperGeneric,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LoadNamedGeneric_ptr(self, ptr: *mut LoadNamedGeneric, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_8528(self, ptr: *mut LoadSignedIntConstantTypedArrayElement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_4d58(self, ptr: *mut LoadSignedIntTypedArrayElement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LoadTaggedField_ptr(self, ptr: *mut LoadTaggedField, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LoadTaggedFieldByFieldIndex_ptr(
        self,
        ptr: *mut LoadTaggedFieldByFieldIndex,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LoadTypedArrayLength_ptr(self, ptr: *mut LoadTypedArrayLength, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LoadUint32DataViewElement_ptr(
        self,
        ptr: *mut LoadUint32DataViewElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_3545(self, ptr: *mut LoadUnsignedIntConstantTypedArrayElement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_036d(self, ptr: *mut LoadUnsignedIntTypedArrayElement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_LogicalNot_ptr(self, ptr: *mut LogicalNot, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_MajorGCForCompilerTesting_ptr(
        self,
        ptr: *mut MajorGCForCompilerTesting,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_MapPrototypeGet_ptr(self, ptr: *mut MapPrototypeGet, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_MapPrototypeGetInt32Key_ptr(
        self,
        ptr: *mut MapPrototypeGetInt32Key,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_MaybeGrowFastElements_ptr(
        self,
        ptr: *mut MaybeGrowFastElements,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_MigrateMapIfNeeded_ptr(self, ptr: *mut MigrateMapIfNeeded, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_NewConsString_ptr(self, ptr: *mut NewConsString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_NumberToString_ptr(self, ptr: *mut NumberToString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ObjectIsArray_ptr(self, ptr: *mut ObjectIsArray, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Phi_ptr(self, ptr: *mut Phi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ProcessWasmArgument_ptr(self, ptr: *mut ProcessWasmArgument, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ReduceInterruptBudgetForLoop_ptr(
        self,
        ptr: *mut ReduceInterruptBudgetForLoop,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_52c2(self, ptr: *mut ReduceInterruptBudgetForReturn, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_RegisterInput_ptr(self, ptr: *mut RegisterInput, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_RestLength_ptr(self, ptr: *mut RestLength, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Retain_ptr(self, ptr: *mut Retain, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Return_ptr(self, ptr: *mut Return, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ReturnedValue_ptr(self, ptr: *mut ReturnedValue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_RootConstant_ptr(self, ptr: *mut RootConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_07d3(self, ptr: *mut SetContinuationPreservedEmbedderData, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_SetKeyedGeneric_ptr(self, ptr: *mut SetKeyedGeneric, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_SetNamedGeneric_ptr(self, ptr: *mut SetNamedGeneric, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_SetPendingMessage_ptr(self, ptr: *mut SetPendingMessage, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_SetPrototypeHas_ptr(self, ptr: *mut SetPrototypeHas, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_SmiConstant_ptr(self, ptr: *mut SmiConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_SmiToString_ptr(self, ptr: *mut SmiToString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_e96e(self, ptr: *mut StoreContextSlotWithWriteBarrier, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_8f9b(self, ptr: *mut StoreDoubleConstantTypedArrayElement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StoreDoubleDataViewElement_ptr(
        self,
        ptr: *mut StoreDoubleDataViewElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StoreDoubleTypedArrayElement_ptr(
        self,
        ptr: *mut StoreDoubleTypedArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_e063(self, ptr: *mut StoreFixedArrayElementNoWriteBarrier, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_e147(self, ptr: *mut StoreFixedArrayElementWithWriteBarrier, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StoreFixedDoubleArrayElement_ptr(
        self,
        ptr: *mut StoreFixedDoubleArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StoreFixedDoubleArrayHole_ptr(
        self,
        ptr: *mut StoreFixedDoubleArrayHole,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_c270(self, ptr: *mut StoreFixedHoleyDoubleArrayElement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StoreFloat64_ptr(self, ptr: *mut StoreFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StoreFloat64ContextCell_ptr(
        self,
        ptr: *mut StoreFloat64ContextCell,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StoreGlobal_ptr(self, ptr: *mut StoreGlobal, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StoreInArrayLiteralGeneric_ptr(
        self,
        ptr: *mut StoreInArrayLiteralGeneric,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StoreInt32_ptr(self, ptr: *mut StoreInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StoreInt32ContextCell_ptr(
        self,
        ptr: *mut StoreInt32ContextCell,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StoreInt32DataViewElement_ptr(
        self,
        ptr: *mut StoreInt32DataViewElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_1c88(self, ptr: *mut StoreIntConstantTypedArrayElement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StoreIntTypedArrayElement_ptr(
        self,
        ptr: *mut StoreIntTypedArrayElement,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StoreMap_ptr(self, ptr: *mut StoreMap, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StoreSmiContextCell_ptr(self, ptr: *mut StoreSmiContextCell, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_674d(self, ptr: *mut StoreTaggedFieldNoWriteBarrier, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_77a8(self, ptr: *mut StoreTaggedFieldWithWriteBarrier, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_605c(self, ptr: *mut StoreTrustedPointerFieldWithWriteBarrier, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StringAt_ptr(self, ptr: *mut StringAt, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StringConcat_ptr(self, ptr: *mut StringConcat, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StringEqual_ptr(self, ptr: *mut StringEqual, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StringIndexOf_ptr(self, ptr: *mut StringIndexOf, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StringLength_ptr(self, ptr: *mut StringLength, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StringLocaleCompareIntl_ptr(
        self,
        ptr: *mut StringLocaleCompareIntl,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StringSlice_ptr(self, ptr: *mut StringSlice, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_StringSubstring_ptr(self, ptr: *mut StringSubstring, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Switch_ptr(self, ptr: *mut Switch, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_TaggedCountLeadingZeros_ptr(
        self,
        ptr: *mut TaggedCountLeadingZeros,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_TaggedEqual_ptr(self, ptr: *mut TaggedEqual, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_TaggedIndexConstant_ptr(self, ptr: *mut TaggedIndexConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_TaggedNotEqual_ptr(self, ptr: *mut TaggedNotEqual, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_TestInstanceOf_ptr(self, ptr: *mut TestInstanceOf, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_TestTypeOf_ptr(self, ptr: *mut TestTypeOf, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_TestUndetectable_ptr(self, ptr: *mut TestUndetectable, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Throw_ptr(self, ptr: *mut Throw, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ThrowIfNotCallable_ptr(self, ptr: *mut ThrowIfNotCallable, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ThrowIfNotSuperConstructor_ptr(
        self,
        ptr: *mut ThrowIfNotSuperConstructor,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ThrowReferenceErrorIfTdzHole_ptr(
        self,
        ptr: *mut ThrowReferenceErrorIfTdzHole,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_2149(self, ptr: *mut ThrowSuperAlreadyCalledIfNotTdzHole, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ThrowSuperNotCalledIfTdzHole_ptr(
        self,
        ptr: *mut ThrowSuperNotCalledIfTdzHole,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ToBoolean_ptr(self, ptr: *mut ToBoolean, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ToBooleanLogicalNot_ptr(self, ptr: *mut ToBooleanLogicalNot, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ToName_ptr(self, ptr: *mut ToName, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ToNumberOrNumeric_ptr(self, ptr: *mut ToNumberOrNumeric, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ToObject_ptr(self, ptr: *mut ToObject, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ToString_ptr(self, ptr: *mut ToString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_5722(self, ptr: *mut TransitionAndStoreArrayElement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_TransitionElementsKind_ptr(
        self,
        ptr: *mut TransitionElementsKind,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_0ff0(self, ptr: *mut TransitionElementsKindOrCheckMap, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Trap_ptr(self, ptr: *mut Trap, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_8f90(self, ptr: *mut TruncateCheckedNumberAsSafeIntToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ab92(self, ptr: *mut TruncateCheckedNumberOrOddballToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_8424(self, ptr: *mut TruncateFloat64AsSafeIntToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_TruncateFloat64ToInt32_ptr(
        self,
        ptr: *mut TruncateFloat64ToInt32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_4df3(self, ptr: *mut TruncateHoleyFloat64AsSafeIntToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_TruncateHoleyFloat64ToInt32_ptr(
        self,
        ptr: *mut TruncateHoleyFloat64ToInt32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_TruncateUint32ToInt32_ptr(
        self,
        ptr: *mut TruncateUint32ToInt32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_f9ad(self, ptr: *mut TruncateUnsafeNumberAsSafeIntToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_0028(self, ptr: *mut TruncateUnsafeNumberOrOddballToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_TrustedConstant_ptr(self, ptr: *mut TrustedConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_TurbofanStaticAssert_ptr(self, ptr: *mut TurbofanStaticAssert, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Uint32Constant_ptr(self, ptr: *mut Uint32Constant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Uint32ToNumber_ptr(self, ptr: *mut Uint32ToNumber, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Uint32ToUint8Clamped_ptr(self, ptr: *mut Uint32ToUint8Clamped, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_UnsafeFloat64ToHoleyFloat64_ptr(
        self,
        ptr: *mut UnsafeFloat64ToHoleyFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_UnsafeFloat64ToInt32_ptr(self, ptr: *mut UnsafeFloat64ToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_UnsafeHoleyFloat64ToFloat64_ptr(
        self,
        ptr: *mut UnsafeHoleyFloat64ToFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_UnsafeHoleyFloat64ToInt32_ptr(
        self,
        ptr: *mut UnsafeHoleyFloat64ToInt32,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_UnsafeInt32ToUint32_ptr(self, ptr: *mut UnsafeInt32ToUint32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_f9de(self, ptr: *mut UnsafeNumberOrOddballToFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_d26f(self, ptr: *mut UnsafeNumberOrOddballToHoleyFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_UnsafeNumberToFloat64_ptr(
        self,
        ptr: *mut UnsafeNumberToFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_UnsafeSmiTagFloat64_ptr(self, ptr: *mut UnsafeSmiTagFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_UnsafeSmiTagHoleyFloat64_ptr(
        self,
        ptr: *mut UnsafeSmiTagHoleyFloat64,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_UnsafeSmiTagInt32_ptr(self, ptr: *mut UnsafeSmiTagInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_UnsafeSmiTagIntPtr_ptr(self, ptr: *mut UnsafeSmiTagIntPtr, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_UnsafeSmiTagUint32_ptr(self, ptr: *mut UnsafeSmiTagUint32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_UnsafeSmiUntag_ptr(self, ptr: *mut UnsafeSmiUntag, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_UnwrapStringWrapper_ptr(self, ptr: *mut UnwrapStringWrapper, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_UpdateJSArrayLength_ptr(self, ptr: *mut UpdateJSArrayLength, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_WeakMapPrototypeGet_ptr(self, ptr: *mut WeakMapPrototypeGet, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<NodeBase>(
            Hash::<*const NodeBase> { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }
}

impl<T: Copy> HashEq_Hash<*mut T> {
    #[inline]
    pub unsafe fn container_internal_hash_with_seed_T_usize_const_191_efa89<U: Copy>(
        self,
        ptr: *mut U,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_a2a17::<T>(
            Hash::<*const T> { _empty: 0, _of: std::marker::PhantomData },
            ptr as *const T,
            seed,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEq_Eq<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> HashEq_Eq<*const T> {
    #[inline]
    pub unsafe fn container_internal_call_T_T_const_199_cdd95(self, a: *const T, b: *const T) -> bool { a == b }

    #[inline]
    pub unsafe fn container_internal_call_T_T_const_199_093ef(self, a: *const T, b: *mut T) -> bool {
        a == b as *const T
    }
}

impl<T: Copy> HashEq_Eq<*mut T> {
    #[inline]
    pub unsafe fn container_internal_call_T_T_const_199_fb351<U: Copy>(self, a: *mut T, b: *mut U) -> bool {
        a as *const T == b as *const T
    }
}

impl HashEq_Eq<*mut Isolate> {
    #[inline]
    pub unsafe fn call_Isolate_ptr_mutrtcvoid(self, a: *mut Isolate, b: *const *mut rt::c_void) -> bool {
        (a as *const Isolate).is_null()
    }
}

impl HashEq_Eq<*mut NodeBase> {
    #[inline]
    pub unsafe fn call_NodeBase_ptr_Abort_ptr(self, a: *mut NodeBase, b: *mut Abort) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_6b79(self, a: *mut NodeBase, b: *mut AllocateElementsArray) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_AllocationBlock_ptr(self, a: *mut NodeBase, b: *mut AllocationBlock) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_0f8b(self, a: *mut NodeBase, b: *mut ArgumentsElements) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_ArgumentsLength_ptr(self, a: *mut NodeBase, b: *mut ArgumentsLength) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_aa4b(self, a: *mut NodeBase, b: *mut AssertEscapeAnalysisElided) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_AssertInt32_ptr(self, a: *mut NodeBase, b: *mut AssertInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_AssertPeeled_ptr(self, a: *mut NodeBase, b: *mut AssertPeeled) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_50dc(self, a: *mut NodeBase, b: *mut AssertRangeFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_83ce(self, a: *mut NodeBase, b: *mut AssertRangeInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_AssumeMap_ptr(self, a: *mut NodeBase, b: *mut AssumeMap) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_AssumeType_ptr(self, a: *mut NodeBase, b: *mut AssumeType) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_b74f(self, a: *mut NodeBase, b: *mut BigIntBinaryOperation) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_BigIntCompare_ptr(self, a: *mut NodeBase, b: *mut BigIntCompare) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_BigIntNegate_ptr(self, a: *mut NodeBase, b: *mut BigIntNegate) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_aeb8(self, a: *mut NodeBase, b: *mut BranchIfFloat64Compare) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_5a96(self, a: *mut NodeBase, b: *mut BranchIfFloat64IsHole) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_18cd(self, a: *mut NodeBase, b: *mut BranchIfFloat64IsUndefinedOrHole) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_6cef(self, a: *mut NodeBase, b: *mut BranchIfFloat64ToBooleanTrue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_f954(self, a: *mut NodeBase, b: *mut BranchIfHoleyFloat64ToBooleanTrue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_6054(self, a: *mut NodeBase, b: *mut BranchIfInt32BitwiseAndNonZero) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_f391(self, a: *mut NodeBase, b: *mut BranchIfInt32Compare) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_3809(self, a: *mut NodeBase, b: *mut BranchIfInt32ToBooleanTrue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_b78f(self, a: *mut NodeBase, b: *mut BranchIfIntPtrToBooleanTrue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_dacb(self, a: *mut NodeBase, b: *mut BranchIfJSReceiver) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_79da(self, a: *mut NodeBase, b: *mut BranchIfReferenceEqual) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_56e3(self, a: *mut NodeBase, b: *mut BranchIfRootConstant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_BranchIfSmi_ptr(self, a: *mut NodeBase, b: *mut BranchIfSmi) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_c512(self, a: *mut NodeBase, b: *mut BranchIfToBooleanTrue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_d409(self, a: *mut NodeBase, b: *mut BranchIfTypedArrayBounds) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_ec28(self, a: *mut NodeBase, b: *mut BranchIfUint32Compare) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_0651(self, a: *mut NodeBase, b: *mut BranchIfUndefinedOrNull) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_99b8(self, a: *mut NodeBase, b: *mut BranchIfUndetectable) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_c5a2(self, a: *mut NodeBase, b: *mut BuiltinStringFromCharCode) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_93d8(
        self,
        a: *mut NodeBase,
        b: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Call_ptr(self, a: *mut NodeBase, b: *mut Call) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_CallBuiltin_ptr(self, a: *mut NodeBase, b: *mut CallBuiltin) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_12bf(self, a: *mut NodeBase, b: *mut CallForwardVarargs) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_c79d(self, a: *mut NodeBase, b: *mut CallKnownApiFunction) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_5cd5(self, a: *mut NodeBase, b: *mut CallKnownBuiltin) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_53fb(self, a: *mut NodeBase, b: *mut CallKnownJSFunction) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_CallRuntime_ptr(self, a: *mut NodeBase, b: *mut CallRuntime) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_CallSelf_ptr(self, a: *mut NodeBase, b: *mut CallSelf) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_125f(self, a: *mut NodeBase, b: *mut CallWithArrayLike) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_CallWithSpread_ptr(self, a: *mut NodeBase, b: *mut CallWithSpread) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_90fb(self, a: *mut NodeBase, b: *mut ChangeFloat64ToHoleyFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_8e6f(self, a: *mut NodeBase, b: *mut ChangeInt32ToFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_ba0a(self, a: *mut NodeBase, b: *mut ChangeInt32ToHoleyFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_df21(self, a: *mut NodeBase, b: *mut ChangeIntPtrToFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_a2b1(self, a: *mut NodeBase, b: *mut ChangeUint32ToFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_3665(self, a: *mut NodeBase, b: *mut ChangeUint32ToHoleyFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_b014(self, a: *mut NodeBase, b: *mut CheckCacheIndicesNotCleared) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_8e4c(self, a: *mut NodeBase, b: *mut CheckConstructResult) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_3b67(self, a: *mut NodeBase, b: *mut CheckDerivedConstructResult) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_80e5(self, a: *mut NodeBase, b: *mut CheckDetectableCallable) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_dffa(self, a: *mut NodeBase, b: *mut CheckDynamicValue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_7157(self, a: *mut NodeBase, b: *mut CheckFloat64IsSmi) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_541b(self, a: *mut NodeBase, b: *mut CheckFloat64SameValue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_CheckHeapObject_ptr(self, a: *mut NodeBase, b: *mut CheckHeapObject) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_9ba3(self, a: *mut NodeBase, b: *mut CheckHoleyFloat64IsSmi) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_bc2b(self, a: *mut NodeBase, b: *mut CheckHoleyFloat64NotHoleOrUndefined) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_3b04(self, a: *mut NodeBase, b: *mut CheckHomomorphicMap) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_f323(self, a: *mut NodeBase, b: *mut CheckInstanceType) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_d6ce(self, a: *mut NodeBase, b: *mut CheckInt32Condition) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_CheckInt32IsSmi_ptr(self, a: *mut NodeBase, b: *mut CheckInt32IsSmi) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_338b(self, a: *mut NodeBase, b: *mut CheckIntPtrIsSmi) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_0440(self, a: *mut NodeBase, b: *mut CheckJSDataViewBounds) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_b8e4(self, a: *mut NodeBase, b: *mut CheckJSReceiverOrNullOrUndefined) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_CheckMaglevType_ptr(self, a: *mut NodeBase, b: *mut CheckMaglevType) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_CheckMaps_ptr(self, a: *mut NodeBase, b: *mut CheckMaps) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_b1b5(self, a: *mut NodeBase, b: *mut CheckMapsWithAlreadyLoadedMap) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_c647(self, a: *mut NodeBase, b: *mut CheckMapsWithMigration) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_349b(self, a: *mut NodeBase, b: *mut CheckMapsWithMigrationAndDeopt) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_CheckNotHole_ptr(self, a: *mut NodeBase, b: *mut CheckNotHole) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_5e30(self, a: *mut NodeBase, b: *mut CheckNotUndefined) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_CheckNumber_ptr(self, a: *mut NodeBase, b: *mut CheckNumber) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_CheckSmi_ptr(self, a: *mut NodeBase, b: *mut CheckSmi) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_CheckString_ptr(self, a: *mut NodeBase, b: *mut CheckString) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_7db6(self, a: *mut NodeBase, b: *mut CheckStringOrOddball) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_730c(self, a: *mut NodeBase, b: *mut CheckStringOrStringWrapper) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_CheckSymbol_ptr(self, a: *mut NodeBase, b: *mut CheckSymbol) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_ebb8(self, a: *mut NodeBase, b: *mut CheckTypedArrayBounds) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_ab27(self, a: *mut NodeBase, b: *mut CheckTypedArrayValid) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_f32f(self, a: *mut NodeBase, b: *mut CheckUint32IsSmi) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_CheckValue_ptr(self, a: *mut NodeBase, b: *mut CheckValue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_2cae(self, a: *mut NodeBase, b: *mut CheckValueEqualsInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_bbda(self, a: *mut NodeBase, b: *mut CheckValueEqualsString) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_7ecb(self, a: *mut NodeBase, b: *mut CheckedFloat64ToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_37e5(self, a: *mut NodeBase, b: *mut CheckedFloat64ToSmiSizedInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_5ed4(self, a: *mut NodeBase, b: *mut CheckedFloat64ToUint32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_8299(self, a: *mut NodeBase, b: *mut CheckedHoleyFloat64ToFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_59c0(self, a: *mut NodeBase, b: *mut CheckedHoleyFloat64ToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_62a5(self, a: *mut NodeBase, b: *mut CheckedHoleyFloat64ToSmiSizedInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_29b5(self, a: *mut NodeBase, b: *mut CheckedHoleyFloat64ToUint32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_c322(self, a: *mut NodeBase, b: *mut CheckedInt32ToUint32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_e7ff(self, a: *mut NodeBase, b: *mut CheckedIntPtrToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_87a5(self, a: *mut NodeBase, b: *mut CheckedIntPtrToUint32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_2147(self, a: *mut NodeBase, b: *mut CheckedInternalizedString) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_a487(self, a: *mut NodeBase, b: *mut CheckedNumberOrOddballToFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_9447(self, a: *mut NodeBase, b: *mut CheckedNumberOrOddballToHoleyFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_f624(self, a: *mut NodeBase, b: *mut CheckedNumberOrOddballToUint8Clamped) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_b57e(self, a: *mut NodeBase, b: *mut CheckedNumberToFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_f7cf(self, a: *mut NodeBase, b: *mut CheckedNumberToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_2164(self, a: *mut NodeBase, b: *mut CheckedObjectToIndex) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_1fd5(self, a: *mut NodeBase, b: *mut CheckedSmiDecrement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_b61b(self, a: *mut NodeBase, b: *mut CheckedSmiIncrement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_88dc(self, a: *mut NodeBase, b: *mut CheckedSmiSizedInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_f707(self, a: *mut NodeBase, b: *mut CheckedSmiTagFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_5244(self, a: *mut NodeBase, b: *mut CheckedSmiTagHoleyFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_4013(self, a: *mut NodeBase, b: *mut CheckedSmiTagInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_b1e9(self, a: *mut NodeBase, b: *mut CheckedSmiTagIntPtr) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_1ee7(self, a: *mut NodeBase, b: *mut CheckedSmiTagUint32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_CheckedSmiUntag_ptr(self, a: *mut NodeBase, b: *mut CheckedSmiUntag) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_7f98(self, a: *mut NodeBase, b: *mut CheckedUint32ToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_e9e4(self, a: *mut NodeBase, b: *mut CheckpointedJump) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_ConsStringMap_ptr(self, a: *mut NodeBase, b: *mut ConsStringMap) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_ConstantGapMove_ptr(self, a: *mut NodeBase, b: *mut ConstantGapMove) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Construct_ptr(self, a: *mut NodeBase, b: *mut Construct) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_3e48(self, a: *mut NodeBase, b: *mut ConstructForwardVarargs) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_18d3(self, a: *mut NodeBase, b: *mut ConstructWithSpread) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_bbeb(self, a: *mut NodeBase, b: *mut ConvertHoleToUndefined) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_ConvertReceiver_ptr(self, a: *mut NodeBase, b: *mut ConvertReceiver) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_7123(self, a: *mut NodeBase, b: *mut CreateArrayLiteral) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_CreateClosure_ptr(self, a: *mut NodeBase, b: *mut CreateClosure) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_244f(self, a: *mut NodeBase, b: *mut CreateFastArrayElements) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_a009(self, a: *mut NodeBase, b: *mut CreateFunctionContext) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_c9a7(self, a: *mut NodeBase, b: *mut CreateObjectLiteral) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_8e54(self, a: *mut NodeBase, b: *mut CreateRegExpLiteral) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_e3f4(self, a: *mut NodeBase, b: *mut CreateShallowArrayLiteral) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_878a(self, a: *mut NodeBase, b: *mut CreateShallowObjectLiteral) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Dead_ptr(self, a: *mut NodeBase, b: *mut Dead) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_DeadValue_ptr(self, a: *mut NodeBase, b: *mut DeadValue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_DebugBreak_ptr(self, a: *mut NodeBase, b: *mut DebugBreak) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_c2be(self, a: *mut NodeBase, b: *mut DefineKeyedOwnGeneric) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_3f59(self, a: *mut NodeBase, b: *mut DefineNamedOwnGeneric) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_DeleteProperty_ptr(self, a: *mut NodeBase, b: *mut DeleteProperty) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Deopt_ptr(self, a: *mut NodeBase, b: *mut Deopt) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_8063(self, a: *mut NodeBase, b: *mut EnsureWritableFastElements) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_1828(self, a: *mut NodeBase, b: *mut ExtendPropertiesBackingStore) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_abfd(self, a: *mut NodeBase, b: *mut FastCreateClosure) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Float64Abs_ptr(self, a: *mut NodeBase, b: *mut Float64Abs) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Float64Add_ptr(self, a: *mut NodeBase, b: *mut Float64Add) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Float64Compare_ptr(self, a: *mut NodeBase, b: *mut Float64Compare) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Float64Constant_ptr(self, a: *mut NodeBase, b: *mut Float64Constant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_beda(self, a: *mut NodeBase, b: *mut Float64CountLeadingZeros) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Float64Divide_ptr(self, a: *mut NodeBase, b: *mut Float64Divide) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_10cf(self, a: *mut NodeBase, b: *mut Float64Exponentiate) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_048d(self, a: *mut NodeBase, b: *mut Float64Ieee754Binary) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_4970(self, a: *mut NodeBase, b: *mut Float64Ieee754Unary) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Float64Max_ptr(self, a: *mut NodeBase, b: *mut Float64Max) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Float64Min_ptr(self, a: *mut NodeBase, b: *mut Float64Min) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Float64Modulus_ptr(self, a: *mut NodeBase, b: *mut Float64Modulus) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Float64Multiply_ptr(self, a: *mut NodeBase, b: *mut Float64Multiply) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Float64Negate_ptr(self, a: *mut NodeBase, b: *mut Float64Negate) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Float64Round_ptr(self, a: *mut NodeBase, b: *mut Float64Round) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_a79f(self, a: *mut NodeBase, b: *mut Float64RoundToFloat32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_a258(self, a: *mut NodeBase, b: *mut Float64SameValue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_e908(self, a: *mut NodeBase, b: *mut Float64SpeculateSafeAdd) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Float64Sqrt_ptr(self, a: *mut NodeBase, b: *mut Float64Sqrt) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Float64Subtract_ptr(self, a: *mut NodeBase, b: *mut Float64Subtract) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_620c(self, a: *mut NodeBase, b: *mut Float64ToBoolean) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_eadb(self, a: *mut NodeBase, b: *mut Float64ToSilencedFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Float64ToString_ptr(self, a: *mut NodeBase, b: *mut Float64ToString) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Float64ToTagged_ptr(self, a: *mut NodeBase, b: *mut Float64ToTagged) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_8369(self, a: *mut NodeBase, b: *mut Float64ToUint8Clamped) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_ForInNext_ptr(self, a: *mut NodeBase, b: *mut ForInNext) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_ForInPrepare_ptr(self, a: *mut NodeBase, b: *mut ForInPrepare) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_FulfillPromise_ptr(self, a: *mut NodeBase, b: *mut FulfillPromise) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_58a1(self, a: *mut NodeBase, b: *mut FunctionEntryStackCheck) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_GapMove_ptr(self, a: *mut NodeBase, b: *mut GapMove) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_b736(self, a: *mut NodeBase, b: *mut GeneratorRestoreRegister) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_GeneratorStore_ptr(self, a: *mut NodeBase, b: *mut GeneratorStore) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_GenericAdd_ptr(self, a: *mut NodeBase, b: *mut GenericAdd) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_4ba7(self, a: *mut NodeBase, b: *mut GenericBitwiseAnd) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_617d(self, a: *mut NodeBase, b: *mut GenericBitwiseNot) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_1254(self, a: *mut NodeBase, b: *mut GenericBitwiseOr) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_6c6b(self, a: *mut NodeBase, b: *mut GenericBitwiseXor) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_7f9f(self, a: *mut NodeBase, b: *mut GenericDecrement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_GenericDivide_ptr(self, a: *mut NodeBase, b: *mut GenericDivide) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_GenericEqual_ptr(self, a: *mut NodeBase, b: *mut GenericEqual) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_5952(self, a: *mut NodeBase, b: *mut GenericExponentiate) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_1aea(self, a: *mut NodeBase, b: *mut GenericGreaterThan) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_4ace(self, a: *mut NodeBase, b: *mut GenericGreaterThanOrEqual) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_a4e2(self, a: *mut NodeBase, b: *mut GenericIncrement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_GenericLessThan_ptr(self, a: *mut NodeBase, b: *mut GenericLessThan) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_d48b(self, a: *mut NodeBase, b: *mut GenericLessThanOrEqual) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_GenericModulus_ptr(self, a: *mut NodeBase, b: *mut GenericModulus) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_GenericMultiply_ptr(self, a: *mut NodeBase, b: *mut GenericMultiply) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_GenericNegate_ptr(self, a: *mut NodeBase, b: *mut GenericNegate) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_1ee6(self, a: *mut NodeBase, b: *mut GenericShiftLeft) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_a1b9(self, a: *mut NodeBase, b: *mut GenericShiftRight) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_0eed(self, a: *mut NodeBase, b: *mut GenericShiftRightLogical) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_9745(self, a: *mut NodeBase, b: *mut GenericStrictEqual) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_GenericSubtract_ptr(self, a: *mut NodeBase, b: *mut GenericSubtract) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_c19e(self, a: *mut NodeBase, b: *mut GetContinuationPreservedEmbedderData) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_GetIterator_ptr(self, a: *mut NodeBase, b: *mut GetIterator) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_GetKeyedGeneric_ptr(self, a: *mut NodeBase, b: *mut GetKeyedGeneric) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_07f7(self, a: *mut NodeBase, b: *mut GetSecondReturnedValue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_3c0c(self, a: *mut NodeBase, b: *mut GetTemplateObject) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_1c9c(self, a: *mut NodeBase, b: *mut HandleNoHeapWritesInterrupt) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_ef30(self, a: *mut NodeBase, b: *mut HasInPrototypeChain) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_HeapConstant_ptr(self, a: *mut NodeBase, b: *mut HeapConstant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_428e(self, a: *mut NodeBase, b: *mut HoleyFloat64Constant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_9eb4(self, a: *mut NodeBase, b: *mut HoleyFloat64IsUndefinedOrHole) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_fb9f(self, a: *mut NodeBase, b: *mut HoleyFloat64ToTagged) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Identity_ptr(self, a: *mut NodeBase, b: *mut Identity) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_InitialValue_ptr(self, a: *mut NodeBase, b: *mut InitialValue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_d3b6(self, a: *mut NodeBase, b: *mut InlinedAllocation) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_5dfd(self, a: *mut NodeBase, b: *mut Int32AbsWithOverflow) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Int32Add_ptr(self, a: *mut NodeBase, b: *mut Int32Add) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_5016(self, a: *mut NodeBase, b: *mut Int32AddWithOverflow) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Int32BitwiseAnd_ptr(self, a: *mut NodeBase, b: *mut Int32BitwiseAnd) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Int32BitwiseNot_ptr(self, a: *mut NodeBase, b: *mut Int32BitwiseNot) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Int32BitwiseOr_ptr(self, a: *mut NodeBase, b: *mut Int32BitwiseOr) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Int32BitwiseXor_ptr(self, a: *mut NodeBase, b: *mut Int32BitwiseXor) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Int32Compare_ptr(self, a: *mut NodeBase, b: *mut Int32Compare) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Int32Constant_ptr(self, a: *mut NodeBase, b: *mut Int32Constant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_3a22(self, a: *mut NodeBase, b: *mut Int32CountLeadingZeros) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Int32Decrement_ptr(self, a: *mut NodeBase, b: *mut Int32Decrement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_9401(self, a: *mut NodeBase, b: *mut Int32DecrementWithOverflow) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Int32Divide_ptr(self, a: *mut NodeBase, b: *mut Int32Divide) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_563a(self, a: *mut NodeBase, b: *mut Int32DivideWithOverflow) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Int32Increment_ptr(self, a: *mut NodeBase, b: *mut Int32Increment) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_9b3b(self, a: *mut NodeBase, b: *mut Int32IncrementWithOverflow) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_18f1(self, a: *mut NodeBase, b: *mut Int32ModulusWithOverflow) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Int32Multiply_ptr(self, a: *mut NodeBase, b: *mut Int32Multiply) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_876a(self, a: *mut NodeBase, b: *mut Int32MultiplyOverflownBits) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_5908(self, a: *mut NodeBase, b: *mut Int32MultiplyWithOverflow) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_31b5(self, a: *mut NodeBase, b: *mut Int32NegateWithOverflow) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Int32ShiftLeft_ptr(self, a: *mut NodeBase, b: *mut Int32ShiftLeft) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Int32ShiftRight_ptr(self, a: *mut NodeBase, b: *mut Int32ShiftRight) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_59b6(self, a: *mut NodeBase, b: *mut Int32ShiftRightLogical) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Int32Subtract_ptr(self, a: *mut NodeBase, b: *mut Int32Subtract) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_37ff(self, a: *mut NodeBase, b: *mut Int32SubtractWithOverflow) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Int32ToBoolean_ptr(self, a: *mut NodeBase, b: *mut Int32ToBoolean) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Int32ToNumber_ptr(self, a: *mut NodeBase, b: *mut Int32ToNumber) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Int32ToString_ptr(self, a: *mut NodeBase, b: *mut Int32ToString) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_978b(self, a: *mut NodeBase, b: *mut Int32ToUint8Clamped) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_IntPtrConstant_ptr(self, a: *mut NodeBase, b: *mut IntPtrConstant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_IntPtrToBoolean_ptr(self, a: *mut NodeBase, b: *mut IntPtrToBoolean) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_IntPtrToNumber_ptr(self, a: *mut NodeBase, b: *mut IntPtrToNumber) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Jump_ptr(self, a: *mut NodeBase, b: *mut Jump) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_JumpLoop_ptr(self, a: *mut NodeBase, b: *mut JumpLoop) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_LoadContextSlot_ptr(self, a: *mut NodeBase, b: *mut LoadContextSlot) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_7015(self, a: *mut NodeBase, b: *mut LoadContextSlotNoCells) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_f25f(self, a: *mut NodeBase, b: *mut LoadDataViewByteLength) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_8227(self, a: *mut NodeBase, b: *mut LoadDataViewDataPointer) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_6ece(self, a: *mut NodeBase, b: *mut LoadDictionaryField) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_6279(self, a: *mut NodeBase, b: *mut LoadDoubleConstantTypedArrayElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_5993(self, a: *mut NodeBase, b: *mut LoadDoubleDataViewElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_da7a(self, a: *mut NodeBase, b: *mut LoadDoubleTypedArrayElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_60b5(self, a: *mut NodeBase, b: *mut LoadEnumCacheLength) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_9247(self, a: *mut NodeBase, b: *mut LoadFixedArrayElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_6df1(self, a: *mut NodeBase, b: *mut LoadFixedDoubleArrayElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_LoadFloat64_ptr(self, a: *mut NodeBase, b: *mut LoadFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_LoadGlobal_ptr(self, a: *mut NodeBase, b: *mut LoadGlobal) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_8190(self, a: *mut NodeBase, b: *mut LoadHoleyFixedDoubleArrayElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_LoadInt32_ptr(self, a: *mut NodeBase, b: *mut LoadInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_cd40(self, a: *mut NodeBase, b: *mut LoadInt32DataViewElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_c04b(self, a: *mut NodeBase, b: *mut LoadNamedFromSuperGeneric) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_c871(self, a: *mut NodeBase, b: *mut LoadNamedGeneric) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_50b8(
        self,
        a: *mut NodeBase,
        b: *mut LoadSignedIntConstantTypedArrayElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_bcb0(self, a: *mut NodeBase, b: *mut LoadSignedIntTypedArrayElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_LoadTaggedField_ptr(self, a: *mut NodeBase, b: *mut LoadTaggedField) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_384a(self, a: *mut NodeBase, b: *mut LoadTaggedFieldByFieldIndex) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_da59(self, a: *mut NodeBase, b: *mut LoadTypedArrayLength) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_e418(self, a: *mut NodeBase, b: *mut LoadUint32DataViewElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_fb1a(
        self,
        a: *mut NodeBase,
        b: *mut LoadUnsignedIntConstantTypedArrayElement,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_a7ba(self, a: *mut NodeBase, b: *mut LoadUnsignedIntTypedArrayElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_LogicalNot_ptr(self, a: *mut NodeBase, b: *mut LogicalNot) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_269b(self, a: *mut NodeBase, b: *mut MajorGCForCompilerTesting) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_MapPrototypeGet_ptr(self, a: *mut NodeBase, b: *mut MapPrototypeGet) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_5330(self, a: *mut NodeBase, b: *mut MapPrototypeGetInt32Key) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_7273(self, a: *mut NodeBase, b: *mut MaybeGrowFastElements) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_b640(self, a: *mut NodeBase, b: *mut MigrateMapIfNeeded) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_NewConsString_ptr(self, a: *mut NodeBase, b: *mut NewConsString) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_NumberToString_ptr(self, a: *mut NodeBase, b: *mut NumberToString) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_ObjectIsArray_ptr(self, a: *mut NodeBase, b: *mut ObjectIsArray) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Phi_ptr(self, a: *mut NodeBase, b: *mut Phi) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_78b5(self, a: *mut NodeBase, b: *mut ProcessWasmArgument) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_1f21(self, a: *mut NodeBase, b: *mut ReduceInterruptBudgetForLoop) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_55ee(self, a: *mut NodeBase, b: *mut ReduceInterruptBudgetForReturn) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_RegisterInput_ptr(self, a: *mut NodeBase, b: *mut RegisterInput) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_RestLength_ptr(self, a: *mut NodeBase, b: *mut RestLength) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Retain_ptr(self, a: *mut NodeBase, b: *mut Retain) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Return_ptr(self, a: *mut NodeBase, b: *mut Return) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_ReturnedValue_ptr(self, a: *mut NodeBase, b: *mut ReturnedValue) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_RootConstant_ptr(self, a: *mut NodeBase, b: *mut RootConstant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_afda(self, a: *mut NodeBase, b: *mut SetContinuationPreservedEmbedderData) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_SetKeyedGeneric_ptr(self, a: *mut NodeBase, b: *mut SetKeyedGeneric) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_SetNamedGeneric_ptr(self, a: *mut NodeBase, b: *mut SetNamedGeneric) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_94dd(self, a: *mut NodeBase, b: *mut SetPendingMessage) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_SetPrototypeHas_ptr(self, a: *mut NodeBase, b: *mut SetPrototypeHas) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_SmiConstant_ptr(self, a: *mut NodeBase, b: *mut SmiConstant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_SmiToString_ptr(self, a: *mut NodeBase, b: *mut SmiToString) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_a151(self, a: *mut NodeBase, b: *mut StoreContextSlotWithWriteBarrier) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_f590(self, a: *mut NodeBase, b: *mut StoreDoubleConstantTypedArrayElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_cf26(self, a: *mut NodeBase, b: *mut StoreDoubleDataViewElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_050b(self, a: *mut NodeBase, b: *mut StoreDoubleTypedArrayElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_e5dd(self, a: *mut NodeBase, b: *mut StoreFixedArrayElementNoWriteBarrier) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_b412(
        self,
        a: *mut NodeBase,
        b: *mut StoreFixedArrayElementWithWriteBarrier,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_3c14(self, a: *mut NodeBase, b: *mut StoreFixedDoubleArrayElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_e64e(self, a: *mut NodeBase, b: *mut StoreFixedDoubleArrayHole) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_6615(self, a: *mut NodeBase, b: *mut StoreFixedHoleyDoubleArrayElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_StoreFloat64_ptr(self, a: *mut NodeBase, b: *mut StoreFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_bd98(self, a: *mut NodeBase, b: *mut StoreFloat64ContextCell) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_StoreGlobal_ptr(self, a: *mut NodeBase, b: *mut StoreGlobal) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_8fa4(self, a: *mut NodeBase, b: *mut StoreInArrayLiteralGeneric) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_StoreInt32_ptr(self, a: *mut NodeBase, b: *mut StoreInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_8125(self, a: *mut NodeBase, b: *mut StoreInt32ContextCell) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_2251(self, a: *mut NodeBase, b: *mut StoreInt32DataViewElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_b37d(self, a: *mut NodeBase, b: *mut StoreIntConstantTypedArrayElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_85b6(self, a: *mut NodeBase, b: *mut StoreIntTypedArrayElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_StoreMap_ptr(self, a: *mut NodeBase, b: *mut StoreMap) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_9660(self, a: *mut NodeBase, b: *mut StoreSmiContextCell) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_4f68(self, a: *mut NodeBase, b: *mut StoreTaggedFieldNoWriteBarrier) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_1464(self, a: *mut NodeBase, b: *mut StoreTaggedFieldWithWriteBarrier) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_e8e1(
        self,
        a: *mut NodeBase,
        b: *mut StoreTrustedPointerFieldWithWriteBarrier,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_StringAt_ptr(self, a: *mut NodeBase, b: *mut StringAt) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_StringConcat_ptr(self, a: *mut NodeBase, b: *mut StringConcat) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_StringEqual_ptr(self, a: *mut NodeBase, b: *mut StringEqual) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_StringIndexOf_ptr(self, a: *mut NodeBase, b: *mut StringIndexOf) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_StringLength_ptr(self, a: *mut NodeBase, b: *mut StringLength) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_79e7(self, a: *mut NodeBase, b: *mut StringLocaleCompareIntl) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_StringSlice_ptr(self, a: *mut NodeBase, b: *mut StringSlice) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_StringSubstring_ptr(self, a: *mut NodeBase, b: *mut StringSubstring) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Switch_ptr(self, a: *mut NodeBase, b: *mut Switch) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_5347(self, a: *mut NodeBase, b: *mut TaggedCountLeadingZeros) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_TaggedEqual_ptr(self, a: *mut NodeBase, b: *mut TaggedEqual) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_62dd(self, a: *mut NodeBase, b: *mut TaggedIndexConstant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_TaggedNotEqual_ptr(self, a: *mut NodeBase, b: *mut TaggedNotEqual) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_TestInstanceOf_ptr(self, a: *mut NodeBase, b: *mut TestInstanceOf) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_TestTypeOf_ptr(self, a: *mut NodeBase, b: *mut TestTypeOf) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_12d5(self, a: *mut NodeBase, b: *mut TestUndetectable) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Throw_ptr(self, a: *mut NodeBase, b: *mut Throw) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_4c01(self, a: *mut NodeBase, b: *mut ThrowIfNotCallable) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_86f2(self, a: *mut NodeBase, b: *mut ThrowIfNotSuperConstructor) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_7dab(self, a: *mut NodeBase, b: *mut ThrowReferenceErrorIfTdzHole) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_3545(self, a: *mut NodeBase, b: *mut ThrowSuperAlreadyCalledIfNotTdzHole) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_6582(self, a: *mut NodeBase, b: *mut ThrowSuperNotCalledIfTdzHole) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_ToBoolean_ptr(self, a: *mut NodeBase, b: *mut ToBoolean) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_a12d(self, a: *mut NodeBase, b: *mut ToBooleanLogicalNot) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_ToName_ptr(self, a: *mut NodeBase, b: *mut ToName) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_4ca4(self, a: *mut NodeBase, b: *mut ToNumberOrNumeric) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_ToObject_ptr(self, a: *mut NodeBase, b: *mut ToObject) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_ToString_ptr(self, a: *mut NodeBase, b: *mut ToString) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_0ffb(self, a: *mut NodeBase, b: *mut TransitionAndStoreArrayElement) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_7691(self, a: *mut NodeBase, b: *mut TransitionElementsKind) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_98b1(self, a: *mut NodeBase, b: *mut TransitionElementsKindOrCheckMap) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Trap_ptr(self, a: *mut NodeBase, b: *mut Trap) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_8652(
        self,
        a: *mut NodeBase,
        b: *mut TruncateCheckedNumberAsSafeIntToInt32,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_96b2(
        self,
        a: *mut NodeBase,
        b: *mut TruncateCheckedNumberOrOddballToInt32,
    ) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_4aac(self, a: *mut NodeBase, b: *mut TruncateFloat64AsSafeIntToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_c386(self, a: *mut NodeBase, b: *mut TruncateFloat64ToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_e18f(self, a: *mut NodeBase, b: *mut TruncateHoleyFloat64AsSafeIntToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_f9a8(self, a: *mut NodeBase, b: *mut TruncateHoleyFloat64ToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_7638(self, a: *mut NodeBase, b: *mut TruncateUint32ToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_030b(self, a: *mut NodeBase, b: *mut TruncateUnsafeNumberAsSafeIntToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_7ba2(self, a: *mut NodeBase, b: *mut TruncateUnsafeNumberOrOddballToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_TrustedConstant_ptr(self, a: *mut NodeBase, b: *mut TrustedConstant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_5e53(self, a: *mut NodeBase, b: *mut TurbofanStaticAssert) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Uint32Constant_ptr(self, a: *mut NodeBase, b: *mut Uint32Constant) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_Uint32ToNumber_ptr(self, a: *mut NodeBase, b: *mut Uint32ToNumber) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_503a(self, a: *mut NodeBase, b: *mut Uint32ToUint8Clamped) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_572d(self, a: *mut NodeBase, b: *mut UnsafeFloat64ToHoleyFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_3f25(self, a: *mut NodeBase, b: *mut UnsafeFloat64ToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_3e6e(self, a: *mut NodeBase, b: *mut UnsafeHoleyFloat64ToFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_3383(self, a: *mut NodeBase, b: *mut UnsafeHoleyFloat64ToInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_f965(self, a: *mut NodeBase, b: *mut UnsafeInt32ToUint32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_d32c(self, a: *mut NodeBase, b: *mut UnsafeNumberOrOddballToFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_b6e4(self, a: *mut NodeBase, b: *mut UnsafeNumberOrOddballToHoleyFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_5893(self, a: *mut NodeBase, b: *mut UnsafeNumberToFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_e4f4(self, a: *mut NodeBase, b: *mut UnsafeSmiTagFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_f28f(self, a: *mut NodeBase, b: *mut UnsafeSmiTagHoleyFloat64) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_a019(self, a: *mut NodeBase, b: *mut UnsafeSmiTagInt32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_f3ce(self, a: *mut NodeBase, b: *mut UnsafeSmiTagIntPtr) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_1fd8(self, a: *mut NodeBase, b: *mut UnsafeSmiTagUint32) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_UnsafeSmiUntag_ptr(self, a: *mut NodeBase, b: *mut UnsafeSmiUntag) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_aa8e(self, a: *mut NodeBase, b: *mut UnwrapStringWrapper) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_0b80(self, a: *mut NodeBase, b: *mut UpdateJSArrayLength) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }

    #[inline]
    pub unsafe fn call_NodeBase_ptr_08ce(self, a: *mut NodeBase, b: *mut WeakMapPrototypeGet) -> bool {
        a as *const NodeBase == &raw const (*b).base.base.base.base.base.base
    }
}
