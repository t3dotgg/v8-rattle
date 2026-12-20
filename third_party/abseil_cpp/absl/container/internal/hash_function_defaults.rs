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

use std::marker::PhantomData;
use std::ptr;
use crate::lib::string_view::{eq, string_view};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::mutable_page::MutablePage;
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
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::CallWithValue;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashWithSeed, HashWithSeed_2};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{Identifier, Node};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{Binding, Scope};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFAState;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringHash {
    pub _empty: u8,
}

impl StringHash {
    #[inline]
    pub unsafe fn hash_with_seed(self, v: string_view, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_hash(Hash::<string_view> { _empty: 0, _of: PhantomData }, v, seed)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringEq {
    pub _empty: u8,
}

impl StringEq {
    #[inline]
    pub unsafe fn call(self, lhs: string_view, rhs: string_view) -> bool { eq(lhs, rhs) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEqHash<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> HashEqHash<*const T> {
    #[inline]
    pub unsafe fn hash_with_seed_ptr(self, ptr: *const T, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<*const T> { _empty: 0, _of: PhantomData }, ptr, seed)
    }
}

impl<T: Copy> HashEqHash<T> {
    #[inline]
    pub unsafe fn hash_with_seed<U: Copy>(self, ptr: *mut U, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<_, *const U>(Hash::<*const U> { _empty: 0, _of: PhantomData }, ptr, seed)
    }
}

impl HashEqHash<*mut Isolate> {
    #[inline]
    pub unsafe fn hash_with_seed_mutrtcvoid(self, ptr: *const *mut rt::c_void, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<_, *const Isolate>(
            Hash::<*const Isolate> { _empty: 0, _of: PhantomData },
            ptr::null(),
            seed,
        )
    }
}

impl HashEqHash<*mut NodeBase> {
    #[inline]
    pub unsafe fn hash_with_seed_abort(self, ptr: *mut Abort, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_allocate_elements_array(self, ptr: *mut AllocateElementsArray, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_allocation_block(self, ptr: *mut AllocationBlock, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_arguments_elements(self, ptr: *mut ArgumentsElements, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_arguments_length(self, ptr: *mut ArgumentsLength, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_assert_int32(self, ptr: *mut AssertInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_assert_peeled(self, ptr: *mut AssertPeeled, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_assert_range_float64(self, ptr: *mut AssertRangeFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_assert_range_int32(self, ptr: *mut AssertRangeInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_assume_map(self, ptr: *mut AssumeMap, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_assume_type(self, ptr: *mut AssumeType, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_bigint_binary_operation(self, ptr: *mut BigIntBinaryOperation, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_bigint_compare(self, ptr: *mut BigIntCompare, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_bigint_negate(self, ptr: *mut BigIntNegate, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_int32_compare(self, ptr: *mut BranchIfInt32Compare, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_js_receiver(self, ptr: *mut BranchIfJSReceiver, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_root_constant(self, ptr: *mut BranchIfRootConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_smi(self, ptr: *mut BranchIfSmi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_uint32_compare(self, ptr: *mut BranchIfUint32Compare, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_undetectable(self, ptr: *mut BranchIfUndetectable, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call(self, ptr: *mut Call, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_builtin(self, ptr: *mut CallBuiltin, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_forward_varargs(self, ptr: *mut CallForwardVarargs, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_known_api_function(self, ptr: *mut CallKnownApiFunction, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_known_builtin(self, ptr: *mut CallKnownBuiltin, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_known_js_function(self, ptr: *mut CallKnownJSFunction, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_runtime(self, ptr: *mut CallRuntime, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_self(self, ptr: *mut CallSelf, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_with_array_like(self, ptr: *mut CallWithArrayLike, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_with_spread(self, ptr: *mut CallWithSpread, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_change_int32_to_float64(self, ptr: *mut ChangeInt32ToFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_change_uint32_to_float64(self, ptr: *mut ChangeUint32ToFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_construct_result(self, ptr: *mut CheckConstructResult, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_dynamic_value(self, ptr: *mut CheckDynamicValue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_float64_is_smi(self, ptr: *mut CheckFloat64IsSmi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_float64_same_value(self, ptr: *mut CheckFloat64SameValue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_heap_object(self, ptr: *mut CheckHeapObject, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_homomorphic_map(self, ptr: *mut CheckHomomorphicMap, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_instance_type(self, ptr: *mut CheckInstanceType, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_int32_condition(self, ptr: *mut CheckInt32Condition, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_int32_is_smi(self, ptr: *mut CheckInt32IsSmi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_int_ptr_is_smi(self, ptr: *mut CheckIntPtrIsSmi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_maglev_type(self, ptr: *mut CheckMaglevType, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_maps(self, ptr: *mut CheckMaps, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_not_hole(self, ptr: *mut CheckNotHole, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_not_undefined(self, ptr: *mut CheckNotUndefined, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_number(self, ptr: *mut CheckNumber, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_smi(self, ptr: *mut CheckSmi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_string(self, ptr: *mut CheckString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_string_or_oddball(self, ptr: *mut CheckStringOrOddball, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_symbol(self, ptr: *mut CheckSymbol, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_typed_array_bounds(self, ptr: *mut CheckTypedArrayBounds, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_typed_array_valid(self, ptr: *mut CheckTypedArrayValid, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_uint32_is_smi(self, ptr: *mut CheckUint32IsSmi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_value(self, ptr: *mut CheckValue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_value_equals_int32(self, ptr: *mut CheckValueEqualsInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_float64_to_int32(self, ptr: *mut CheckedFloat64ToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_int32_to_uint32(self, ptr: *mut CheckedInt32ToUint32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_int_ptr_to_int32(self, ptr: *mut CheckedIntPtrToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_number_to_int32(self, ptr: *mut CheckedNumberToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_object_to_index(self, ptr: *mut CheckedObjectToIndex, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_decrement(self, ptr: *mut CheckedSmiDecrement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_increment(self, ptr: *mut CheckedSmiIncrement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_sized_int32(self, ptr: *mut CheckedSmiSizedInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_tag_float64(self, ptr: *mut CheckedSmiTagFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_tag_int32(self, ptr: *mut CheckedSmiTagInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_tag_int_ptr(self, ptr: *mut CheckedSmiTagIntPtr, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_tag_uint32(self, ptr: *mut CheckedSmiTagUint32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_untag(self, ptr: *mut CheckedSmiUntag, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_uint32_to_int32(self, ptr: *mut CheckedUint32ToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checkpointed_jump(self, ptr: *mut CheckpointedJump, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_cons_string_map(self, ptr: *mut ConsStringMap, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_constant_gap_move(self, ptr: *mut ConstantGapMove, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_construct(self, ptr: *mut Construct, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_construct_with_spread(self, ptr: *mut ConstructWithSpread, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_convert_receiver(self, ptr: *mut ConvertReceiver, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_array_literal(self, ptr: *mut CreateArrayLiteral, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_closure(self, ptr: *mut CreateClosure, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_function_context(self, ptr: *mut CreateFunctionContext, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_object_literal(self, ptr: *mut CreateObjectLiteral, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_regexp_literal(self, ptr: *mut CreateRegExpLiteral, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_dead(self, ptr: *mut Dead, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_dead_value(self, ptr: *mut DeadValue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_debug_break(self, ptr: *mut DebugBreak, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_define_keyed_own_generic(self, ptr: *mut DefineKeyedOwnGeneric, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_define_named_own_generic(self, ptr: *mut DefineNamedOwnGeneric, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_delete_property(self, ptr: *mut DeleteProperty, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_deopt(self, ptr: *mut Deopt, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_fast_create_closure(self, ptr: *mut FastCreateClosure, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_abs(self, ptr: *mut Float64Abs, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_add(self, ptr: *mut Float64Add, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_compare(self, ptr: *mut Float64Compare, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_constant(self, ptr: *mut Float64Constant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_divide(self, ptr: *mut Float64Divide, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_exponentiate(self, ptr: *mut Float64Exponentiate, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_ieee754_binary(self, ptr: *mut Float64Ieee754Binary, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_ieee754_unary(self, ptr: *mut Float64Ieee754Unary, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_max(self, ptr: *mut Float64Max, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_min(self, ptr: *mut Float64Min, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_modulus(self, ptr: *mut Float64Modulus, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_multiply(self, ptr: *mut Float64Multiply, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_negate(self, ptr: *mut Float64Negate, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_round(self, ptr: *mut Float64Round, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_round_to_float32(self, ptr: *mut Float64RoundToFloat32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_same_value(self, ptr: *mut Float64SameValue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_sqrt(self, ptr: *mut Float64Sqrt, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_subtract(self, ptr: *mut Float64Subtract, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_to_boolean(self, ptr: *mut Float64ToBoolean, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_to_string(self, ptr: *mut Float64ToString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_to_tagged(self, ptr: *mut Float64ToTagged, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_to_uint8_clamped(self, ptr: *mut Float64ToUint8Clamped, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_for_in_next(self, ptr: *mut ForInNext, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_for_in_prepare(self, ptr: *mut ForInPrepare, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_fulfill_promise(self, ptr: *mut FulfillPromise, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_gap_move(self, ptr: *mut GapMove, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generator_store(self, ptr: *mut GeneratorStore, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_add(self, ptr: *mut GenericAdd, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_bitwise_and(self, ptr: *mut GenericBitwiseAnd, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_bitwise_not(self, ptr: *mut GenericBitwiseNot, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_bitwise_or(self, ptr: *mut GenericBitwiseOr, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_bitwise_xor(self, ptr: *mut GenericBitwiseXor, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_decrement(self, ptr: *mut GenericDecrement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_divide(self, ptr: *mut GenericDivide, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_equal(self, ptr: *mut GenericEqual, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_exponentiate(self, ptr: *mut GenericExponentiate, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_greater_than(self, ptr: *mut GenericGreaterThan, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_increment(self, ptr: *mut GenericIncrement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_less_than(self, ptr: *mut GenericLessThan, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_modulus(self, ptr: *mut GenericModulus, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_multiply(self, ptr: *mut GenericMultiply, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_negate(self, ptr: *mut GenericNegate, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_shift_left(self, ptr: *mut GenericShiftLeft, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_shift_right(self, ptr: *mut GenericShiftRight, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_strict_equal(self, ptr: *mut GenericStrictEqual, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_subtract(self, ptr: *mut GenericSubtract, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_get_iterator(self, ptr: *mut GetIterator, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_get_keyed_generic(self, ptr: *mut GetKeyedGeneric, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_get_template_object(self, ptr: *mut GetTemplateObject, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_has_in_prototype_chain(self, ptr: *mut HasInPrototypeChain, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_heap_constant(self, ptr: *mut HeapConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_holey_float64_constant(self, ptr: *mut HoleyFloat64Constant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_holey_float64_to_tagged(self, ptr: *mut HoleyFloat64ToTagged, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_identity(self, ptr: *mut Identity, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_initial_value(self, ptr: *mut InitialValue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_inlined_allocation(self, ptr: *mut InlinedAllocation, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_abs_with_overflow(self, ptr: *mut Int32AbsWithOverflow, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_add(self, ptr: *mut Int32Add, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_add_with_overflow(self, ptr: *mut Int32AddWithOverflow, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_bitwise_and(self, ptr: *mut Int32BitwiseAnd, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_bitwise_not(self, ptr: *mut Int32BitwiseNot, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_bitwise_or(self, ptr: *mut Int32BitwiseOr, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_bitwise_xor(self, ptr: *mut Int32BitwiseXor, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_compare(self, ptr: *mut Int32Compare, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_constant(self, ptr: *mut Int32Constant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_decrement(self, ptr: *mut Int32Decrement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_divide(self, ptr: *mut Int32Divide, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_increment(self, ptr: *mut Int32Increment, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_multiply(self, ptr: *mut Int32Multiply, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_shift_left(self, ptr: *mut Int32ShiftLeft, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_shift_right(self, ptr: *mut Int32ShiftRight, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_subtract(self, ptr: *mut Int32Subtract, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_to_boolean(self, ptr: *mut Int32ToBoolean, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_to_number(self, ptr: *mut Int32ToNumber, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_to_string(self, ptr: *mut Int32ToString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_to_uint8_clamped(self, ptr: *mut Int32ToUint8Clamped, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int_ptr_constant(self, ptr: *mut IntPtrConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int_ptr_to_boolean(self, ptr: *mut IntPtrToBoolean, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int_ptr_to_number(self, ptr: *mut IntPtrToNumber, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_jump(self, ptr: *mut Jump, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_jump_loop(self, ptr: *mut JumpLoop, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_context_slot(self, ptr: *mut LoadContextSlot, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_dictionary_field(self, ptr: *mut LoadDictionaryField, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_enum_cache_length(self, ptr: *mut LoadEnumCacheLength, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_fixed_array_element(self, ptr: *mut LoadFixedArrayElement, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_float64(self, ptr: *mut LoadFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_global(self, ptr: *mut LoadGlobal, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_int32(self, ptr: *mut LoadInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_named_generic(self, ptr: *mut LoadNamedGeneric, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_tagged_field(self, ptr: *mut LoadTaggedField, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_typed_array_length(self, ptr: *mut LoadTypedArrayLength, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_logical_not(self, ptr: *mut LogicalNot, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_map_prototype_get(self, ptr: *mut MapPrototypeGet, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_maybe_grow_fast_elements(self, ptr: *mut MaybeGrowFastElements, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_migrate_map_if_needed(self, ptr: *mut MigrateMapIfNeeded, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_new_cons_string(self, ptr: *mut NewConsString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_number_to_string(self, ptr: *mut NumberToString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_object_is_array(self, ptr: *mut ObjectIsArray, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_phi(self, ptr: *mut Phi, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_process_wasm_argument(self, ptr: *mut ProcessWasmArgument, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_register_input(self, ptr: *mut RegisterInput, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_rest_length(self, ptr: *mut RestLength, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_retain(self, ptr: *mut Retain, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_return(self, ptr: *mut Return, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_returned_value(self, ptr: *mut ReturnedValue, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_root_constant(self, ptr: *mut RootConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_set_keyed_generic(self, ptr: *mut SetKeyedGeneric, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_set_named_generic(self, ptr: *mut SetNamedGeneric, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_set_pending_message(self, ptr: *mut SetPendingMessage, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_set_prototype_has(self, ptr: *mut SetPrototypeHas, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_smi_constant(self, ptr: *mut SmiConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_smi_to_string(self, ptr: *mut SmiToString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_float64(self, ptr: *mut StoreFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_global(self, ptr: *mut StoreGlobal, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_int32(self, ptr: *mut StoreInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_int32_context_cell(self, ptr: *mut StoreInt32ContextCell, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_map(self, ptr: *mut StoreMap, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_smi_context_cell(self, ptr: *mut StoreSmiContextCell, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_at(self, ptr: *mut StringAt, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_concat(self, ptr: *mut StringConcat, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_equal(self, ptr: *mut StringEqual, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_index_of(self, ptr: *mut StringIndexOf, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_length(self, ptr: *mut StringLength, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_slice(self, ptr: *mut StringSlice, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_substring(self, ptr: *mut StringSubstring, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_switch(self, ptr: *mut Switch, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_tagged_equal(self, ptr: *mut TaggedEqual, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_tagged_index_constant(self, ptr: *mut TaggedIndexConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_tagged_not_equal(self, ptr: *mut TaggedNotEqual, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_test_instance_of(self, ptr: *mut TestInstanceOf, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_test_type_of(self, ptr: *mut TestTypeOf, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_test_undetectable(self, ptr: *mut TestUndetectable, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_throw(self, ptr: *mut Throw, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_throw_if_not_callable(self, ptr: *mut ThrowIfNotCallable, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_to_boolean(self, ptr: *mut ToBoolean, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_to_boolean_logical_not(self, ptr: *mut ToBooleanLogicalNot, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_to_name(self, ptr: *mut ToName, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_to_number_or_numeric(self, ptr: *mut ToNumberOrNumeric, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_to_object(self, ptr: *mut ToObject, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_to_string(self, ptr: *mut ToString, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_trap(self, ptr: *mut Trap, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_truncate_uint32_to_int32(self, ptr: *mut TruncateUint32ToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_trusted_constant(self, ptr: *mut TrustedConstant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_turbofan_static_assert(self, ptr: *mut TurbofanStaticAssert, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_uint32_constant(self, ptr: *mut Uint32Constant, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_uint32_to_number(self, ptr: *mut Uint32ToNumber, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_uint32_to_uint8_clamped(self, ptr: *mut Uint32ToUint8Clamped, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_float64_to_int32(self, ptr: *mut UnsafeFloat64ToInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_int32_to_uint32(self, ptr: *mut UnsafeInt32ToUint32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_number_to_float64(self, ptr: *mut UnsafeNumberToFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_smi_tag_float64(self, ptr: *mut UnsafeSmiTagFloat64, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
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
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_smi_tag_int32(self, ptr: *mut UnsafeSmiTagInt32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_smi_tag_int_ptr(self, ptr: *mut UnsafeSmiTagIntPtr, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_smi_tag_uint32(self, ptr: *mut UnsafeSmiTagUint32, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_smi_untag(self, ptr: *mut UnsafeSmiUntag, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unwrap_string_wrapper(self, ptr: *mut UnwrapStringWrapper, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_update_js_array_length(self, ptr: *mut UpdateJSArrayLength, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_weak_map_prototype_get(self, ptr: *mut WeakMapPrototypeGet, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<*const NodeBase> { _empty: 0, _of: PhantomData },
            &raw const (*ptr).base.base.base.base.base.base,
            seed,
        )
    }
}

impl<T: Copy> HashEqHash<*mut T> {
    #[inline]
    pub unsafe fn hash_with_seed_ptr<U: Copy>(self, ptr: *mut U, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<*const T> { _empty: 0, _of: PhantomData }, ptr as *const T, seed)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEqEq<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> HashEqEq<*const T> {
    #[inline]
    pub unsafe fn call_ptr(self, a: *const T, b: *const T) -> bool { a == b }

    #[inline]
    pub unsafe fn call(self, a: *const T, b: *mut T) -> bool { a == b as *const T }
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

impl<T: Copy> HashWithSeed_2<*const T, *const T> for HashEqHash<*const T> {
    #[inline(always)]
    unsafe fn hash_with_seed(this: Self, ptr: *const T, seed: usize) -> usize {
        HashEqHash::<*const T>::hash_with_seed_ptr(this, ptr, seed)
    }
}

impl<T: Copy> HashWithSeed_2<*mut HeapObjectHeader, *mut HeapObjectHeader> for HashEqHash<T> {
    #[inline(always)]
    unsafe fn hash_with_seed(this: Self, ptr: *mut HeapObjectHeader, seed: usize) -> usize {
        HashEqHash::<T>::hash_with_seed::<HeapObjectHeader>(this, ptr, seed)
    }
}

#[cfg(feature = "redline")]
impl<T: Copy> HashWithSeed_2<*mut Binding, *mut Binding> for HashEqHash<T> {
    #[inline(always)]
    unsafe fn hash_with_seed(this: Self, ptr: *mut Binding, seed: usize) -> usize {
        HashEqHash::<T>::hash_with_seed::<Binding>(this, ptr, seed)
    }
}

#[cfg(feature = "redline")]
rt::forward!(HashEqHash<*const Node> as HashWithSeed_2<*mut Node, *mut Node>: hash_with_seed(this: Self, ptr: *mut Node, seed: usize) -> usize = Self::hash_with_seed::<Node>);
#[cfg(feature = "unittests")]
rt::forward!(HashEqHash<*mut DFAState> as HashWithSeed_2<*mut DFAState, *mut DFAState>: hash_with_seed(this: Self, ptr: *mut DFAState, seed: usize) -> usize = Self::hash_with_seed::<DFAState>);
#[cfg(feature = "unittests")]
rt::forward!(HashEqHash<*mut Regexp> as HashWithSeed_2<*mut Regexp, *mut Regexp>: hash_with_seed(this: Self, ptr: *mut Regexp, seed: usize) -> usize = Self::hash_with_seed::<Regexp>);
#[cfg(feature = "redline")]
rt::forward!(HashEqHash<*mut Scope> as HashWithSeed_2<*mut Scope, *mut Scope>: hash_with_seed(this: Self, ptr: *mut Scope, seed: usize) -> usize = Self::hash_with_seed::<Scope>);
rt::forward!(HashEqHash<*mut Isolate> as HashWithSeed_2<*mut Isolate, *mut Isolate>: hash_with_seed(this: Self, ptr: *mut Isolate, seed: usize) -> usize = Self::hash_with_seed::<Isolate>);
rt::forward!(HashEqHash<*mut NormalPage> as HashWithSeed_2<*mut NormalPage, *mut NormalPage>: hash_with_seed(this: Self, ptr: *mut NormalPage, seed: usize) -> usize = Self::hash_with_seed::<NormalPage>);
rt::forward!(HashEqHash<*mut Block> as HashWithSeed_2<*mut Block, *mut Block>: hash_with_seed(this: Self, ptr: *mut Block, seed: usize) -> usize = Self::hash_with_seed::<Block>);
rt::forward!(HashEqHash<*mut BasicBlock> as HashWithSeed_2<*mut BasicBlock, *mut BasicBlock>: hash_with_seed(this: Self, ptr: *mut BasicBlock, seed: usize) -> usize = Self::hash_with_seed::<BasicBlock>);
rt::forward!(HashEqHash<*mut DeoptFrame> as HashWithSeed_2<*mut DeoptFrame, *mut DeoptFrame>: hash_with_seed(this: Self, ptr: *mut DeoptFrame, seed: usize) -> usize = Self::hash_with_seed::<DeoptFrame>);
rt::forward!(HashEqHash<*mut InlinedAllocation> as HashWithSeed_2<*mut InlinedAllocation, *mut InlinedAllocation>: hash_with_seed(this: Self, ptr: *mut InlinedAllocation, seed: usize) -> usize = Self::hash_with_seed::<InlinedAllocation>);
rt::forward!(HashEqHash<*mut LoadTaggedField> as HashWithSeed_2<*mut LoadTaggedField, *mut LoadTaggedField>: hash_with_seed(this: Self, ptr: *mut LoadTaggedField, seed: usize) -> usize = Self::hash_with_seed::<LoadTaggedField>);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut NodeBase, *mut NodeBase>: hash_with_seed(this: Self, ptr: *mut NodeBase, seed: usize) -> usize = Self::hash_with_seed::<NodeBase>);
rt::forward!(HashEqHash<*mut Phi> as HashWithSeed_2<*mut Phi, *mut Phi>: hash_with_seed(this: Self, ptr: *mut Phi, seed: usize) -> usize = Self::hash_with_seed::<Phi>);
rt::forward!(HashEqHash<*mut ValueNode> as HashWithSeed_2<*mut ValueNode, *mut ValueNode>: hash_with_seed(this: Self, ptr: *mut ValueNode, seed: usize) -> usize = Self::hash_with_seed::<ValueNode>);
rt::forward!(HashEqHash<*mut VirtualObject> as HashWithSeed_2<*mut VirtualObject, *mut VirtualObject>: hash_with_seed(this: Self, ptr: *mut VirtualObject, seed: usize) -> usize = Self::hash_with_seed::<VirtualObject>);
#[cfg(feature = "redline")]
rt::forward!(HashEqHash<*const Node> as HashWithSeed_2<*mut Identifier, *mut Identifier>: hash_with_seed(this: Self, ptr: *mut Identifier, seed: usize) -> usize = Self::hash_with_seed_identifier);
rt::forward!(HashEqHash<*mut Isolate> as HashWithSeed_2<*const *mut rt::c_void, *mut rt::c_void>: hash_with_seed(this: Self, ptr: *const *mut rt::c_void, seed: usize) -> usize = Self::hash_with_seed_mutrtcvoid);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Abort, *mut Abort>: hash_with_seed(this: Self, ptr: *mut Abort, seed: usize) -> usize = Self::hash_with_seed_abort);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut AllocateElementsArray, *mut AllocateElementsArray>: hash_with_seed(this: Self, ptr: *mut AllocateElementsArray, seed: usize) -> usize = Self::hash_with_seed_allocate_elements_array);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut AllocationBlock, *mut AllocationBlock>: hash_with_seed(this: Self, ptr: *mut AllocationBlock, seed: usize) -> usize = Self::hash_with_seed_allocation_block);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ArgumentsElements, *mut ArgumentsElements>: hash_with_seed(this: Self, ptr: *mut ArgumentsElements, seed: usize) -> usize = Self::hash_with_seed_arguments_elements);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ArgumentsLength, *mut ArgumentsLength>: hash_with_seed(this: Self, ptr: *mut ArgumentsLength, seed: usize) -> usize = Self::hash_with_seed_arguments_length);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut AssertEscapeAnalysisElided, *mut AssertEscapeAnalysisElided>: hash_with_seed(this: Self, ptr: *mut AssertEscapeAnalysisElided, seed: usize) -> usize = Self::hash_with_seed_assert_escape_analysis_elided);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut AssertInt32, *mut AssertInt32>: hash_with_seed(this: Self, ptr: *mut AssertInt32, seed: usize) -> usize = Self::hash_with_seed_assert_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut AssertPeeled, *mut AssertPeeled>: hash_with_seed(this: Self, ptr: *mut AssertPeeled, seed: usize) -> usize = Self::hash_with_seed_assert_peeled);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut AssertRangeFloat64, *mut AssertRangeFloat64>: hash_with_seed(this: Self, ptr: *mut AssertRangeFloat64, seed: usize) -> usize = Self::hash_with_seed_assert_range_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut AssertRangeInt32, *mut AssertRangeInt32>: hash_with_seed(this: Self, ptr: *mut AssertRangeInt32, seed: usize) -> usize = Self::hash_with_seed_assert_range_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut AssumeMap, *mut AssumeMap>: hash_with_seed(this: Self, ptr: *mut AssumeMap, seed: usize) -> usize = Self::hash_with_seed_assume_map);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut AssumeType, *mut AssumeType>: hash_with_seed(this: Self, ptr: *mut AssumeType, seed: usize) -> usize = Self::hash_with_seed_assume_type);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BigIntBinaryOperation, *mut BigIntBinaryOperation>: hash_with_seed(this: Self, ptr: *mut BigIntBinaryOperation, seed: usize) -> usize = Self::hash_with_seed_bigint_binary_operation);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BigIntCompare, *mut BigIntCompare>: hash_with_seed(this: Self, ptr: *mut BigIntCompare, seed: usize) -> usize = Self::hash_with_seed_bigint_compare);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BigIntNegate, *mut BigIntNegate>: hash_with_seed(this: Self, ptr: *mut BigIntNegate, seed: usize) -> usize = Self::hash_with_seed_bigint_negate);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BranchIfFloat64Compare, *mut BranchIfFloat64Compare>: hash_with_seed(this: Self, ptr: *mut BranchIfFloat64Compare, seed: usize) -> usize = Self::hash_with_seed_branch_if_float64_compare);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BranchIfFloat64IsHole, *mut BranchIfFloat64IsHole>: hash_with_seed(this: Self, ptr: *mut BranchIfFloat64IsHole, seed: usize) -> usize = Self::hash_with_seed_branch_if_float64_is_hole);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BranchIfFloat64IsUndefinedOrHole, *mut BranchIfFloat64IsUndefinedOrHole>: hash_with_seed(this: Self, ptr: *mut BranchIfFloat64IsUndefinedOrHole, seed: usize) -> usize = Self::hash_with_seed_branch_if_float64_is_undefined_or_hole);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BranchIfFloat64ToBooleanTrue, *mut BranchIfFloat64ToBooleanTrue>: hash_with_seed(this: Self, ptr: *mut BranchIfFloat64ToBooleanTrue, seed: usize) -> usize = Self::hash_with_seed_branch_if_float64_to_boolean_true);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BranchIfHoleyFloat64ToBooleanTrue, *mut BranchIfHoleyFloat64ToBooleanTrue>: hash_with_seed(this: Self, ptr: *mut BranchIfHoleyFloat64ToBooleanTrue, seed: usize) -> usize = Self::hash_with_seed_branch_if_holey_float64_to_boolean_true);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BranchIfInt32BitwiseAndNonZero, *mut BranchIfInt32BitwiseAndNonZero>: hash_with_seed(this: Self, ptr: *mut BranchIfInt32BitwiseAndNonZero, seed: usize) -> usize = Self::hash_with_seed_branch_if_int32_bitwise_and_non_zero);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BranchIfInt32Compare, *mut BranchIfInt32Compare>: hash_with_seed(this: Self, ptr: *mut BranchIfInt32Compare, seed: usize) -> usize = Self::hash_with_seed_branch_if_int32_compare);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BranchIfInt32ToBooleanTrue, *mut BranchIfInt32ToBooleanTrue>: hash_with_seed(this: Self, ptr: *mut BranchIfInt32ToBooleanTrue, seed: usize) -> usize = Self::hash_with_seed_branch_if_int32_to_boolean_true);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BranchIfIntPtrToBooleanTrue, *mut BranchIfIntPtrToBooleanTrue>: hash_with_seed(this: Self, ptr: *mut BranchIfIntPtrToBooleanTrue, seed: usize) -> usize = Self::hash_with_seed_branch_if_int_ptr_to_boolean_true);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BranchIfJSReceiver, *mut BranchIfJSReceiver>: hash_with_seed(this: Self, ptr: *mut BranchIfJSReceiver, seed: usize) -> usize = Self::hash_with_seed_branch_if_js_receiver);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BranchIfReferenceEqual, *mut BranchIfReferenceEqual>: hash_with_seed(this: Self, ptr: *mut BranchIfReferenceEqual, seed: usize) -> usize = Self::hash_with_seed_branch_if_reference_equal);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BranchIfRootConstant, *mut BranchIfRootConstant>: hash_with_seed(this: Self, ptr: *mut BranchIfRootConstant, seed: usize) -> usize = Self::hash_with_seed_branch_if_root_constant);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BranchIfSmi, *mut BranchIfSmi>: hash_with_seed(this: Self, ptr: *mut BranchIfSmi, seed: usize) -> usize = Self::hash_with_seed_branch_if_smi);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BranchIfToBooleanTrue, *mut BranchIfToBooleanTrue>: hash_with_seed(this: Self, ptr: *mut BranchIfToBooleanTrue, seed: usize) -> usize = Self::hash_with_seed_branch_if_to_boolean_true);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BranchIfTypedArrayBounds, *mut BranchIfTypedArrayBounds>: hash_with_seed(this: Self, ptr: *mut BranchIfTypedArrayBounds, seed: usize) -> usize = Self::hash_with_seed_branch_if_typed_array_bounds);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BranchIfUint32Compare, *mut BranchIfUint32Compare>: hash_with_seed(this: Self, ptr: *mut BranchIfUint32Compare, seed: usize) -> usize = Self::hash_with_seed_branch_if_uint32_compare);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BranchIfUndefinedOrNull, *mut BranchIfUndefinedOrNull>: hash_with_seed(this: Self, ptr: *mut BranchIfUndefinedOrNull, seed: usize) -> usize = Self::hash_with_seed_branch_if_undefined_or_null);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BranchIfUndetectable, *mut BranchIfUndetectable>: hash_with_seed(this: Self, ptr: *mut BranchIfUndetectable, seed: usize) -> usize = Self::hash_with_seed_branch_if_undetectable);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BuiltinStringFromCharCode, *mut BuiltinStringFromCharCode>: hash_with_seed(this: Self, ptr: *mut BuiltinStringFromCharCode, seed: usize) -> usize = Self::hash_with_seed_builtin_string_from_char_code);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut BuiltinStringPrototypeCharCodeOrCodePointAt, *mut BuiltinStringPrototypeCharCodeOrCodePointAt>: hash_with_seed(this: Self, ptr: *mut BuiltinStringPrototypeCharCodeOrCodePointAt, seed: usize) -> usize = Self::hash_with_seed_builtin_string_prototype_char_code_or_code_point_at);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Call, *mut Call>: hash_with_seed(this: Self, ptr: *mut Call, seed: usize) -> usize = Self::hash_with_seed_call);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CallBuiltin, *mut CallBuiltin>: hash_with_seed(this: Self, ptr: *mut CallBuiltin, seed: usize) -> usize = Self::hash_with_seed_call_builtin);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CallForwardVarargs, *mut CallForwardVarargs>: hash_with_seed(this: Self, ptr: *mut CallForwardVarargs, seed: usize) -> usize = Self::hash_with_seed_call_forward_varargs);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CallKnownApiFunction, *mut CallKnownApiFunction>: hash_with_seed(this: Self, ptr: *mut CallKnownApiFunction, seed: usize) -> usize = Self::hash_with_seed_call_known_api_function);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CallKnownBuiltin, *mut CallKnownBuiltin>: hash_with_seed(this: Self, ptr: *mut CallKnownBuiltin, seed: usize) -> usize = Self::hash_with_seed_call_known_builtin);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CallKnownJSFunction, *mut CallKnownJSFunction>: hash_with_seed(this: Self, ptr: *mut CallKnownJSFunction, seed: usize) -> usize = Self::hash_with_seed_call_known_js_function);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CallRuntime, *mut CallRuntime>: hash_with_seed(this: Self, ptr: *mut CallRuntime, seed: usize) -> usize = Self::hash_with_seed_call_runtime);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CallSelf, *mut CallSelf>: hash_with_seed(this: Self, ptr: *mut CallSelf, seed: usize) -> usize = Self::hash_with_seed_call_self);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CallWithArrayLike, *mut CallWithArrayLike>: hash_with_seed(this: Self, ptr: *mut CallWithArrayLike, seed: usize) -> usize = Self::hash_with_seed_call_with_array_like);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CallWithSpread, *mut CallWithSpread>: hash_with_seed(this: Self, ptr: *mut CallWithSpread, seed: usize) -> usize = Self::hash_with_seed_call_with_spread);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ChangeFloat64ToHoleyFloat64, *mut ChangeFloat64ToHoleyFloat64>: hash_with_seed(this: Self, ptr: *mut ChangeFloat64ToHoleyFloat64, seed: usize) -> usize = Self::hash_with_seed_change_float64_to_holey_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ChangeInt32ToFloat64, *mut ChangeInt32ToFloat64>: hash_with_seed(this: Self, ptr: *mut ChangeInt32ToFloat64, seed: usize) -> usize = Self::hash_with_seed_change_int32_to_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ChangeInt32ToHoleyFloat64, *mut ChangeInt32ToHoleyFloat64>: hash_with_seed(this: Self, ptr: *mut ChangeInt32ToHoleyFloat64, seed: usize) -> usize = Self::hash_with_seed_change_int32_to_holey_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ChangeIntPtrToFloat64, *mut ChangeIntPtrToFloat64>: hash_with_seed(this: Self, ptr: *mut ChangeIntPtrToFloat64, seed: usize) -> usize = Self::hash_with_seed_change_int_ptr_to_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ChangeUint32ToFloat64, *mut ChangeUint32ToFloat64>: hash_with_seed(this: Self, ptr: *mut ChangeUint32ToFloat64, seed: usize) -> usize = Self::hash_with_seed_change_uint32_to_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ChangeUint32ToHoleyFloat64, *mut ChangeUint32ToHoleyFloat64>: hash_with_seed(this: Self, ptr: *mut ChangeUint32ToHoleyFloat64, seed: usize) -> usize = Self::hash_with_seed_change_uint32_to_holey_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckCacheIndicesNotCleared, *mut CheckCacheIndicesNotCleared>: hash_with_seed(this: Self, ptr: *mut CheckCacheIndicesNotCleared, seed: usize) -> usize = Self::hash_with_seed_check_cache_indices_not_cleared);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckConstructResult, *mut CheckConstructResult>: hash_with_seed(this: Self, ptr: *mut CheckConstructResult, seed: usize) -> usize = Self::hash_with_seed_check_construct_result);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckDerivedConstructResult, *mut CheckDerivedConstructResult>: hash_with_seed(this: Self, ptr: *mut CheckDerivedConstructResult, seed: usize) -> usize = Self::hash_with_seed_check_derived_construct_result);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckDetectableCallable, *mut CheckDetectableCallable>: hash_with_seed(this: Self, ptr: *mut CheckDetectableCallable, seed: usize) -> usize = Self::hash_with_seed_check_detectable_callable);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckDynamicValue, *mut CheckDynamicValue>: hash_with_seed(this: Self, ptr: *mut CheckDynamicValue, seed: usize) -> usize = Self::hash_with_seed_check_dynamic_value);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckFloat64IsSmi, *mut CheckFloat64IsSmi>: hash_with_seed(this: Self, ptr: *mut CheckFloat64IsSmi, seed: usize) -> usize = Self::hash_with_seed_check_float64_is_smi);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckFloat64SameValue, *mut CheckFloat64SameValue>: hash_with_seed(this: Self, ptr: *mut CheckFloat64SameValue, seed: usize) -> usize = Self::hash_with_seed_check_float64_same_value);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckHeapObject, *mut CheckHeapObject>: hash_with_seed(this: Self, ptr: *mut CheckHeapObject, seed: usize) -> usize = Self::hash_with_seed_check_heap_object);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckHoleyFloat64IsSmi, *mut CheckHoleyFloat64IsSmi>: hash_with_seed(this: Self, ptr: *mut CheckHoleyFloat64IsSmi, seed: usize) -> usize = Self::hash_with_seed_check_holey_float64_is_smi);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckHoleyFloat64NotHoleOrUndefined, *mut CheckHoleyFloat64NotHoleOrUndefined>: hash_with_seed(this: Self, ptr: *mut CheckHoleyFloat64NotHoleOrUndefined, seed: usize) -> usize = Self::hash_with_seed_check_holey_float64_not_hole_or_undefined);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckHomomorphicMap, *mut CheckHomomorphicMap>: hash_with_seed(this: Self, ptr: *mut CheckHomomorphicMap, seed: usize) -> usize = Self::hash_with_seed_check_homomorphic_map);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckInstanceType, *mut CheckInstanceType>: hash_with_seed(this: Self, ptr: *mut CheckInstanceType, seed: usize) -> usize = Self::hash_with_seed_check_instance_type);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckInt32Condition, *mut CheckInt32Condition>: hash_with_seed(this: Self, ptr: *mut CheckInt32Condition, seed: usize) -> usize = Self::hash_with_seed_check_int32_condition);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckInt32IsSmi, *mut CheckInt32IsSmi>: hash_with_seed(this: Self, ptr: *mut CheckInt32IsSmi, seed: usize) -> usize = Self::hash_with_seed_check_int32_is_smi);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckIntPtrIsSmi, *mut CheckIntPtrIsSmi>: hash_with_seed(this: Self, ptr: *mut CheckIntPtrIsSmi, seed: usize) -> usize = Self::hash_with_seed_check_int_ptr_is_smi);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckJSDataViewBounds, *mut CheckJSDataViewBounds>: hash_with_seed(this: Self, ptr: *mut CheckJSDataViewBounds, seed: usize) -> usize = Self::hash_with_seed_check_js_data_view_bounds);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckJSReceiverOrNullOrUndefined, *mut CheckJSReceiverOrNullOrUndefined>: hash_with_seed(this: Self, ptr: *mut CheckJSReceiverOrNullOrUndefined, seed: usize) -> usize = Self::hash_with_seed_check_js_receiver_or_null_or_undefined);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckMaglevType, *mut CheckMaglevType>: hash_with_seed(this: Self, ptr: *mut CheckMaglevType, seed: usize) -> usize = Self::hash_with_seed_check_maglev_type);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckMaps, *mut CheckMaps>: hash_with_seed(this: Self, ptr: *mut CheckMaps, seed: usize) -> usize = Self::hash_with_seed_check_maps);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckMapsWithAlreadyLoadedMap, *mut CheckMapsWithAlreadyLoadedMap>: hash_with_seed(this: Self, ptr: *mut CheckMapsWithAlreadyLoadedMap, seed: usize) -> usize = Self::hash_with_seed_check_maps_with_already_loaded_map);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckMapsWithMigration, *mut CheckMapsWithMigration>: hash_with_seed(this: Self, ptr: *mut CheckMapsWithMigration, seed: usize) -> usize = Self::hash_with_seed_check_maps_with_migration);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckMapsWithMigrationAndDeopt, *mut CheckMapsWithMigrationAndDeopt>: hash_with_seed(this: Self, ptr: *mut CheckMapsWithMigrationAndDeopt, seed: usize) -> usize = Self::hash_with_seed_check_maps_with_migration_and_deopt);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckNotHole, *mut CheckNotHole>: hash_with_seed(this: Self, ptr: *mut CheckNotHole, seed: usize) -> usize = Self::hash_with_seed_check_not_hole);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckNotUndefined, *mut CheckNotUndefined>: hash_with_seed(this: Self, ptr: *mut CheckNotUndefined, seed: usize) -> usize = Self::hash_with_seed_check_not_undefined);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckNumber, *mut CheckNumber>: hash_with_seed(this: Self, ptr: *mut CheckNumber, seed: usize) -> usize = Self::hash_with_seed_check_number);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckSmi, *mut CheckSmi>: hash_with_seed(this: Self, ptr: *mut CheckSmi, seed: usize) -> usize = Self::hash_with_seed_check_smi);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckString, *mut CheckString>: hash_with_seed(this: Self, ptr: *mut CheckString, seed: usize) -> usize = Self::hash_with_seed_check_string);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckStringOrOddball, *mut CheckStringOrOddball>: hash_with_seed(this: Self, ptr: *mut CheckStringOrOddball, seed: usize) -> usize = Self::hash_with_seed_check_string_or_oddball);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckStringOrStringWrapper, *mut CheckStringOrStringWrapper>: hash_with_seed(this: Self, ptr: *mut CheckStringOrStringWrapper, seed: usize) -> usize = Self::hash_with_seed_check_string_or_string_wrapper);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckSymbol, *mut CheckSymbol>: hash_with_seed(this: Self, ptr: *mut CheckSymbol, seed: usize) -> usize = Self::hash_with_seed_check_symbol);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckTypedArrayBounds, *mut CheckTypedArrayBounds>: hash_with_seed(this: Self, ptr: *mut CheckTypedArrayBounds, seed: usize) -> usize = Self::hash_with_seed_check_typed_array_bounds);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckTypedArrayValid, *mut CheckTypedArrayValid>: hash_with_seed(this: Self, ptr: *mut CheckTypedArrayValid, seed: usize) -> usize = Self::hash_with_seed_check_typed_array_valid);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckUint32IsSmi, *mut CheckUint32IsSmi>: hash_with_seed(this: Self, ptr: *mut CheckUint32IsSmi, seed: usize) -> usize = Self::hash_with_seed_check_uint32_is_smi);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckValue, *mut CheckValue>: hash_with_seed(this: Self, ptr: *mut CheckValue, seed: usize) -> usize = Self::hash_with_seed_check_value);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckValueEqualsInt32, *mut CheckValueEqualsInt32>: hash_with_seed(this: Self, ptr: *mut CheckValueEqualsInt32, seed: usize) -> usize = Self::hash_with_seed_check_value_equals_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckValueEqualsString, *mut CheckValueEqualsString>: hash_with_seed(this: Self, ptr: *mut CheckValueEqualsString, seed: usize) -> usize = Self::hash_with_seed_check_value_equals_string);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedFloat64ToInt32, *mut CheckedFloat64ToInt32>: hash_with_seed(this: Self, ptr: *mut CheckedFloat64ToInt32, seed: usize) -> usize = Self::hash_with_seed_checked_float64_to_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedFloat64ToSmiSizedInt32, *mut CheckedFloat64ToSmiSizedInt32>: hash_with_seed(this: Self, ptr: *mut CheckedFloat64ToSmiSizedInt32, seed: usize) -> usize = Self::hash_with_seed_checked_float64_to_smi_sized_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedFloat64ToUint32, *mut CheckedFloat64ToUint32>: hash_with_seed(this: Self, ptr: *mut CheckedFloat64ToUint32, seed: usize) -> usize = Self::hash_with_seed_checked_float64_to_uint32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedHoleyFloat64ToFloat64, *mut CheckedHoleyFloat64ToFloat64>: hash_with_seed(this: Self, ptr: *mut CheckedHoleyFloat64ToFloat64, seed: usize) -> usize = Self::hash_with_seed_checked_holey_float64_to_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedHoleyFloat64ToInt32, *mut CheckedHoleyFloat64ToInt32>: hash_with_seed(this: Self, ptr: *mut CheckedHoleyFloat64ToInt32, seed: usize) -> usize = Self::hash_with_seed_checked_holey_float64_to_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedHoleyFloat64ToSmiSizedInt32, *mut CheckedHoleyFloat64ToSmiSizedInt32>: hash_with_seed(this: Self, ptr: *mut CheckedHoleyFloat64ToSmiSizedInt32, seed: usize) -> usize = Self::hash_with_seed_checked_holey_float64_to_smi_sized_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedHoleyFloat64ToUint32, *mut CheckedHoleyFloat64ToUint32>: hash_with_seed(this: Self, ptr: *mut CheckedHoleyFloat64ToUint32, seed: usize) -> usize = Self::hash_with_seed_checked_holey_float64_to_uint32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedInt32ToUint32, *mut CheckedInt32ToUint32>: hash_with_seed(this: Self, ptr: *mut CheckedInt32ToUint32, seed: usize) -> usize = Self::hash_with_seed_checked_int32_to_uint32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedIntPtrToInt32, *mut CheckedIntPtrToInt32>: hash_with_seed(this: Self, ptr: *mut CheckedIntPtrToInt32, seed: usize) -> usize = Self::hash_with_seed_checked_int_ptr_to_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedIntPtrToUint32, *mut CheckedIntPtrToUint32>: hash_with_seed(this: Self, ptr: *mut CheckedIntPtrToUint32, seed: usize) -> usize = Self::hash_with_seed_checked_int_ptr_to_uint32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedInternalizedString, *mut CheckedInternalizedString>: hash_with_seed(this: Self, ptr: *mut CheckedInternalizedString, seed: usize) -> usize = Self::hash_with_seed_checked_internalized_string);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedNumberOrOddballToFloat64, *mut CheckedNumberOrOddballToFloat64>: hash_with_seed(this: Self, ptr: *mut CheckedNumberOrOddballToFloat64, seed: usize) -> usize = Self::hash_with_seed_checked_number_or_oddball_to_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedNumberOrOddballToHoleyFloat64, *mut CheckedNumberOrOddballToHoleyFloat64>: hash_with_seed(this: Self, ptr: *mut CheckedNumberOrOddballToHoleyFloat64, seed: usize) -> usize = Self::hash_with_seed_checked_number_or_oddball_to_holey_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedNumberOrOddballToUint8Clamped, *mut CheckedNumberOrOddballToUint8Clamped>: hash_with_seed(this: Self, ptr: *mut CheckedNumberOrOddballToUint8Clamped, seed: usize) -> usize = Self::hash_with_seed_checked_number_or_oddball_to_uint8_clamped);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedNumberToFloat64, *mut CheckedNumberToFloat64>: hash_with_seed(this: Self, ptr: *mut CheckedNumberToFloat64, seed: usize) -> usize = Self::hash_with_seed_checked_number_to_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedNumberToInt32, *mut CheckedNumberToInt32>: hash_with_seed(this: Self, ptr: *mut CheckedNumberToInt32, seed: usize) -> usize = Self::hash_with_seed_checked_number_to_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedObjectToIndex, *mut CheckedObjectToIndex>: hash_with_seed(this: Self, ptr: *mut CheckedObjectToIndex, seed: usize) -> usize = Self::hash_with_seed_checked_object_to_index);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedSmiDecrement, *mut CheckedSmiDecrement>: hash_with_seed(this: Self, ptr: *mut CheckedSmiDecrement, seed: usize) -> usize = Self::hash_with_seed_checked_smi_decrement);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedSmiIncrement, *mut CheckedSmiIncrement>: hash_with_seed(this: Self, ptr: *mut CheckedSmiIncrement, seed: usize) -> usize = Self::hash_with_seed_checked_smi_increment);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedSmiSizedInt32, *mut CheckedSmiSizedInt32>: hash_with_seed(this: Self, ptr: *mut CheckedSmiSizedInt32, seed: usize) -> usize = Self::hash_with_seed_checked_smi_sized_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedSmiTagFloat64, *mut CheckedSmiTagFloat64>: hash_with_seed(this: Self, ptr: *mut CheckedSmiTagFloat64, seed: usize) -> usize = Self::hash_with_seed_checked_smi_tag_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedSmiTagHoleyFloat64, *mut CheckedSmiTagHoleyFloat64>: hash_with_seed(this: Self, ptr: *mut CheckedSmiTagHoleyFloat64, seed: usize) -> usize = Self::hash_with_seed_checked_smi_tag_holey_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedSmiTagInt32, *mut CheckedSmiTagInt32>: hash_with_seed(this: Self, ptr: *mut CheckedSmiTagInt32, seed: usize) -> usize = Self::hash_with_seed_checked_smi_tag_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedSmiTagIntPtr, *mut CheckedSmiTagIntPtr>: hash_with_seed(this: Self, ptr: *mut CheckedSmiTagIntPtr, seed: usize) -> usize = Self::hash_with_seed_checked_smi_tag_int_ptr);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedSmiTagUint32, *mut CheckedSmiTagUint32>: hash_with_seed(this: Self, ptr: *mut CheckedSmiTagUint32, seed: usize) -> usize = Self::hash_with_seed_checked_smi_tag_uint32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedSmiUntag, *mut CheckedSmiUntag>: hash_with_seed(this: Self, ptr: *mut CheckedSmiUntag, seed: usize) -> usize = Self::hash_with_seed_checked_smi_untag);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckedUint32ToInt32, *mut CheckedUint32ToInt32>: hash_with_seed(this: Self, ptr: *mut CheckedUint32ToInt32, seed: usize) -> usize = Self::hash_with_seed_checked_uint32_to_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CheckpointedJump, *mut CheckpointedJump>: hash_with_seed(this: Self, ptr: *mut CheckpointedJump, seed: usize) -> usize = Self::hash_with_seed_checkpointed_jump);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ConsStringMap, *mut ConsStringMap>: hash_with_seed(this: Self, ptr: *mut ConsStringMap, seed: usize) -> usize = Self::hash_with_seed_cons_string_map);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ConstantGapMove, *mut ConstantGapMove>: hash_with_seed(this: Self, ptr: *mut ConstantGapMove, seed: usize) -> usize = Self::hash_with_seed_constant_gap_move);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Construct, *mut Construct>: hash_with_seed(this: Self, ptr: *mut Construct, seed: usize) -> usize = Self::hash_with_seed_construct);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ConstructForwardVarargs, *mut ConstructForwardVarargs>: hash_with_seed(this: Self, ptr: *mut ConstructForwardVarargs, seed: usize) -> usize = Self::hash_with_seed_construct_forward_varargs);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ConstructWithSpread, *mut ConstructWithSpread>: hash_with_seed(this: Self, ptr: *mut ConstructWithSpread, seed: usize) -> usize = Self::hash_with_seed_construct_with_spread);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ConvertHoleToUndefined, *mut ConvertHoleToUndefined>: hash_with_seed(this: Self, ptr: *mut ConvertHoleToUndefined, seed: usize) -> usize = Self::hash_with_seed_convert_hole_to_undefined);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ConvertReceiver, *mut ConvertReceiver>: hash_with_seed(this: Self, ptr: *mut ConvertReceiver, seed: usize) -> usize = Self::hash_with_seed_convert_receiver);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CreateArrayLiteral, *mut CreateArrayLiteral>: hash_with_seed(this: Self, ptr: *mut CreateArrayLiteral, seed: usize) -> usize = Self::hash_with_seed_create_array_literal);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CreateClosure, *mut CreateClosure>: hash_with_seed(this: Self, ptr: *mut CreateClosure, seed: usize) -> usize = Self::hash_with_seed_create_closure);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CreateFastArrayElements, *mut CreateFastArrayElements>: hash_with_seed(this: Self, ptr: *mut CreateFastArrayElements, seed: usize) -> usize = Self::hash_with_seed_create_fast_array_elements);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CreateFunctionContext, *mut CreateFunctionContext>: hash_with_seed(this: Self, ptr: *mut CreateFunctionContext, seed: usize) -> usize = Self::hash_with_seed_create_function_context);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CreateObjectLiteral, *mut CreateObjectLiteral>: hash_with_seed(this: Self, ptr: *mut CreateObjectLiteral, seed: usize) -> usize = Self::hash_with_seed_create_object_literal);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CreateRegExpLiteral, *mut CreateRegExpLiteral>: hash_with_seed(this: Self, ptr: *mut CreateRegExpLiteral, seed: usize) -> usize = Self::hash_with_seed_create_regexp_literal);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CreateShallowArrayLiteral, *mut CreateShallowArrayLiteral>: hash_with_seed(this: Self, ptr: *mut CreateShallowArrayLiteral, seed: usize) -> usize = Self::hash_with_seed_create_shallow_array_literal);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut CreateShallowObjectLiteral, *mut CreateShallowObjectLiteral>: hash_with_seed(this: Self, ptr: *mut CreateShallowObjectLiteral, seed: usize) -> usize = Self::hash_with_seed_create_shallow_object_literal);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Dead, *mut Dead>: hash_with_seed(this: Self, ptr: *mut Dead, seed: usize) -> usize = Self::hash_with_seed_dead);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut DeadValue, *mut DeadValue>: hash_with_seed(this: Self, ptr: *mut DeadValue, seed: usize) -> usize = Self::hash_with_seed_dead_value);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut DebugBreak, *mut DebugBreak>: hash_with_seed(this: Self, ptr: *mut DebugBreak, seed: usize) -> usize = Self::hash_with_seed_debug_break);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut DefineKeyedOwnGeneric, *mut DefineKeyedOwnGeneric>: hash_with_seed(this: Self, ptr: *mut DefineKeyedOwnGeneric, seed: usize) -> usize = Self::hash_with_seed_define_keyed_own_generic);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut DefineNamedOwnGeneric, *mut DefineNamedOwnGeneric>: hash_with_seed(this: Self, ptr: *mut DefineNamedOwnGeneric, seed: usize) -> usize = Self::hash_with_seed_define_named_own_generic);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut DeleteProperty, *mut DeleteProperty>: hash_with_seed(this: Self, ptr: *mut DeleteProperty, seed: usize) -> usize = Self::hash_with_seed_delete_property);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Deopt, *mut Deopt>: hash_with_seed(this: Self, ptr: *mut Deopt, seed: usize) -> usize = Self::hash_with_seed_deopt);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut EnsureWritableFastElements, *mut EnsureWritableFastElements>: hash_with_seed(this: Self, ptr: *mut EnsureWritableFastElements, seed: usize) -> usize = Self::hash_with_seed_ensure_writable_fast_elements);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ExtendPropertiesBackingStore, *mut ExtendPropertiesBackingStore>: hash_with_seed(this: Self, ptr: *mut ExtendPropertiesBackingStore, seed: usize) -> usize = Self::hash_with_seed_extend_properties_backing_store);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut FastCreateClosure, *mut FastCreateClosure>: hash_with_seed(this: Self, ptr: *mut FastCreateClosure, seed: usize) -> usize = Self::hash_with_seed_fast_create_closure);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64Abs, *mut Float64Abs>: hash_with_seed(this: Self, ptr: *mut Float64Abs, seed: usize) -> usize = Self::hash_with_seed_float64_abs);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64Add, *mut Float64Add>: hash_with_seed(this: Self, ptr: *mut Float64Add, seed: usize) -> usize = Self::hash_with_seed_float64_add);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64Compare, *mut Float64Compare>: hash_with_seed(this: Self, ptr: *mut Float64Compare, seed: usize) -> usize = Self::hash_with_seed_float64_compare);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64Constant, *mut Float64Constant>: hash_with_seed(this: Self, ptr: *mut Float64Constant, seed: usize) -> usize = Self::hash_with_seed_float64_constant);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64CountLeadingZeros, *mut Float64CountLeadingZeros>: hash_with_seed(this: Self, ptr: *mut Float64CountLeadingZeros, seed: usize) -> usize = Self::hash_with_seed_float64_count_leading_zeros);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64Divide, *mut Float64Divide>: hash_with_seed(this: Self, ptr: *mut Float64Divide, seed: usize) -> usize = Self::hash_with_seed_float64_divide);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64Exponentiate, *mut Float64Exponentiate>: hash_with_seed(this: Self, ptr: *mut Float64Exponentiate, seed: usize) -> usize = Self::hash_with_seed_float64_exponentiate);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64Ieee754Binary, *mut Float64Ieee754Binary>: hash_with_seed(this: Self, ptr: *mut Float64Ieee754Binary, seed: usize) -> usize = Self::hash_with_seed_float64_ieee754_binary);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64Ieee754Unary, *mut Float64Ieee754Unary>: hash_with_seed(this: Self, ptr: *mut Float64Ieee754Unary, seed: usize) -> usize = Self::hash_with_seed_float64_ieee754_unary);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64Max, *mut Float64Max>: hash_with_seed(this: Self, ptr: *mut Float64Max, seed: usize) -> usize = Self::hash_with_seed_float64_max);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64Min, *mut Float64Min>: hash_with_seed(this: Self, ptr: *mut Float64Min, seed: usize) -> usize = Self::hash_with_seed_float64_min);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64Modulus, *mut Float64Modulus>: hash_with_seed(this: Self, ptr: *mut Float64Modulus, seed: usize) -> usize = Self::hash_with_seed_float64_modulus);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64Multiply, *mut Float64Multiply>: hash_with_seed(this: Self, ptr: *mut Float64Multiply, seed: usize) -> usize = Self::hash_with_seed_float64_multiply);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64Negate, *mut Float64Negate>: hash_with_seed(this: Self, ptr: *mut Float64Negate, seed: usize) -> usize = Self::hash_with_seed_float64_negate);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64Round, *mut Float64Round>: hash_with_seed(this: Self, ptr: *mut Float64Round, seed: usize) -> usize = Self::hash_with_seed_float64_round);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64RoundToFloat32, *mut Float64RoundToFloat32>: hash_with_seed(this: Self, ptr: *mut Float64RoundToFloat32, seed: usize) -> usize = Self::hash_with_seed_float64_round_to_float32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64SameValue, *mut Float64SameValue>: hash_with_seed(this: Self, ptr: *mut Float64SameValue, seed: usize) -> usize = Self::hash_with_seed_float64_same_value);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64SpeculateSafeAdd, *mut Float64SpeculateSafeAdd>: hash_with_seed(this: Self, ptr: *mut Float64SpeculateSafeAdd, seed: usize) -> usize = Self::hash_with_seed_float64_speculate_safe_add);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64Sqrt, *mut Float64Sqrt>: hash_with_seed(this: Self, ptr: *mut Float64Sqrt, seed: usize) -> usize = Self::hash_with_seed_float64_sqrt);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64Subtract, *mut Float64Subtract>: hash_with_seed(this: Self, ptr: *mut Float64Subtract, seed: usize) -> usize = Self::hash_with_seed_float64_subtract);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64ToBoolean, *mut Float64ToBoolean>: hash_with_seed(this: Self, ptr: *mut Float64ToBoolean, seed: usize) -> usize = Self::hash_with_seed_float64_to_boolean);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64ToSilencedFloat64, *mut Float64ToSilencedFloat64>: hash_with_seed(this: Self, ptr: *mut Float64ToSilencedFloat64, seed: usize) -> usize = Self::hash_with_seed_float64_to_silenced_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64ToString, *mut Float64ToString>: hash_with_seed(this: Self, ptr: *mut Float64ToString, seed: usize) -> usize = Self::hash_with_seed_float64_to_string);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64ToTagged, *mut Float64ToTagged>: hash_with_seed(this: Self, ptr: *mut Float64ToTagged, seed: usize) -> usize = Self::hash_with_seed_float64_to_tagged);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Float64ToUint8Clamped, *mut Float64ToUint8Clamped>: hash_with_seed(this: Self, ptr: *mut Float64ToUint8Clamped, seed: usize) -> usize = Self::hash_with_seed_float64_to_uint8_clamped);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ForInNext, *mut ForInNext>: hash_with_seed(this: Self, ptr: *mut ForInNext, seed: usize) -> usize = Self::hash_with_seed_for_in_next);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ForInPrepare, *mut ForInPrepare>: hash_with_seed(this: Self, ptr: *mut ForInPrepare, seed: usize) -> usize = Self::hash_with_seed_for_in_prepare);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut FulfillPromise, *mut FulfillPromise>: hash_with_seed(this: Self, ptr: *mut FulfillPromise, seed: usize) -> usize = Self::hash_with_seed_fulfill_promise);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut FunctionEntryStackCheck, *mut FunctionEntryStackCheck>: hash_with_seed(this: Self, ptr: *mut FunctionEntryStackCheck, seed: usize) -> usize = Self::hash_with_seed_function_entry_stack_check);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GapMove, *mut GapMove>: hash_with_seed(this: Self, ptr: *mut GapMove, seed: usize) -> usize = Self::hash_with_seed_gap_move);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GeneratorRestoreRegister, *mut GeneratorRestoreRegister>: hash_with_seed(this: Self, ptr: *mut GeneratorRestoreRegister, seed: usize) -> usize = Self::hash_with_seed_generator_restore_register);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GeneratorStore, *mut GeneratorStore>: hash_with_seed(this: Self, ptr: *mut GeneratorStore, seed: usize) -> usize = Self::hash_with_seed_generator_store);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericAdd, *mut GenericAdd>: hash_with_seed(this: Self, ptr: *mut GenericAdd, seed: usize) -> usize = Self::hash_with_seed_generic_add);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericBitwiseAnd, *mut GenericBitwiseAnd>: hash_with_seed(this: Self, ptr: *mut GenericBitwiseAnd, seed: usize) -> usize = Self::hash_with_seed_generic_bitwise_and);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericBitwiseNot, *mut GenericBitwiseNot>: hash_with_seed(this: Self, ptr: *mut GenericBitwiseNot, seed: usize) -> usize = Self::hash_with_seed_generic_bitwise_not);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericBitwiseOr, *mut GenericBitwiseOr>: hash_with_seed(this: Self, ptr: *mut GenericBitwiseOr, seed: usize) -> usize = Self::hash_with_seed_generic_bitwise_or);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericBitwiseXor, *mut GenericBitwiseXor>: hash_with_seed(this: Self, ptr: *mut GenericBitwiseXor, seed: usize) -> usize = Self::hash_with_seed_generic_bitwise_xor);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericDecrement, *mut GenericDecrement>: hash_with_seed(this: Self, ptr: *mut GenericDecrement, seed: usize) -> usize = Self::hash_with_seed_generic_decrement);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericDivide, *mut GenericDivide>: hash_with_seed(this: Self, ptr: *mut GenericDivide, seed: usize) -> usize = Self::hash_with_seed_generic_divide);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericEqual, *mut GenericEqual>: hash_with_seed(this: Self, ptr: *mut GenericEqual, seed: usize) -> usize = Self::hash_with_seed_generic_equal);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericExponentiate, *mut GenericExponentiate>: hash_with_seed(this: Self, ptr: *mut GenericExponentiate, seed: usize) -> usize = Self::hash_with_seed_generic_exponentiate);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericGreaterThan, *mut GenericGreaterThan>: hash_with_seed(this: Self, ptr: *mut GenericGreaterThan, seed: usize) -> usize = Self::hash_with_seed_generic_greater_than);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericGreaterThanOrEqual, *mut GenericGreaterThanOrEqual>: hash_with_seed(this: Self, ptr: *mut GenericGreaterThanOrEqual, seed: usize) -> usize = Self::hash_with_seed_generic_greater_than_or_equal);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericIncrement, *mut GenericIncrement>: hash_with_seed(this: Self, ptr: *mut GenericIncrement, seed: usize) -> usize = Self::hash_with_seed_generic_increment);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericLessThan, *mut GenericLessThan>: hash_with_seed(this: Self, ptr: *mut GenericLessThan, seed: usize) -> usize = Self::hash_with_seed_generic_less_than);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericLessThanOrEqual, *mut GenericLessThanOrEqual>: hash_with_seed(this: Self, ptr: *mut GenericLessThanOrEqual, seed: usize) -> usize = Self::hash_with_seed_generic_less_than_or_equal);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericModulus, *mut GenericModulus>: hash_with_seed(this: Self, ptr: *mut GenericModulus, seed: usize) -> usize = Self::hash_with_seed_generic_modulus);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericMultiply, *mut GenericMultiply>: hash_with_seed(this: Self, ptr: *mut GenericMultiply, seed: usize) -> usize = Self::hash_with_seed_generic_multiply);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericNegate, *mut GenericNegate>: hash_with_seed(this: Self, ptr: *mut GenericNegate, seed: usize) -> usize = Self::hash_with_seed_generic_negate);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericShiftLeft, *mut GenericShiftLeft>: hash_with_seed(this: Self, ptr: *mut GenericShiftLeft, seed: usize) -> usize = Self::hash_with_seed_generic_shift_left);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericShiftRight, *mut GenericShiftRight>: hash_with_seed(this: Self, ptr: *mut GenericShiftRight, seed: usize) -> usize = Self::hash_with_seed_generic_shift_right);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericShiftRightLogical, *mut GenericShiftRightLogical>: hash_with_seed(this: Self, ptr: *mut GenericShiftRightLogical, seed: usize) -> usize = Self::hash_with_seed_generic_shift_right_logical);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericStrictEqual, *mut GenericStrictEqual>: hash_with_seed(this: Self, ptr: *mut GenericStrictEqual, seed: usize) -> usize = Self::hash_with_seed_generic_strict_equal);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GenericSubtract, *mut GenericSubtract>: hash_with_seed(this: Self, ptr: *mut GenericSubtract, seed: usize) -> usize = Self::hash_with_seed_generic_subtract);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GetContinuationPreservedEmbedderData, *mut GetContinuationPreservedEmbedderData>: hash_with_seed(this: Self, ptr: *mut GetContinuationPreservedEmbedderData, seed: usize) -> usize = Self::hash_with_seed_get_continuation_preserved_embedder_data);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GetIterator, *mut GetIterator>: hash_with_seed(this: Self, ptr: *mut GetIterator, seed: usize) -> usize = Self::hash_with_seed_get_iterator);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GetKeyedGeneric, *mut GetKeyedGeneric>: hash_with_seed(this: Self, ptr: *mut GetKeyedGeneric, seed: usize) -> usize = Self::hash_with_seed_get_keyed_generic);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GetSecondReturnedValue, *mut GetSecondReturnedValue>: hash_with_seed(this: Self, ptr: *mut GetSecondReturnedValue, seed: usize) -> usize = Self::hash_with_seed_get_second_returned_value);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut GetTemplateObject, *mut GetTemplateObject>: hash_with_seed(this: Self, ptr: *mut GetTemplateObject, seed: usize) -> usize = Self::hash_with_seed_get_template_object);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut HandleNoHeapWritesInterrupt, *mut HandleNoHeapWritesInterrupt>: hash_with_seed(this: Self, ptr: *mut HandleNoHeapWritesInterrupt, seed: usize) -> usize = Self::hash_with_seed_handle_no_heap_writes_interrupt);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut HasInPrototypeChain, *mut HasInPrototypeChain>: hash_with_seed(this: Self, ptr: *mut HasInPrototypeChain, seed: usize) -> usize = Self::hash_with_seed_has_in_prototype_chain);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut HeapConstant, *mut HeapConstant>: hash_with_seed(this: Self, ptr: *mut HeapConstant, seed: usize) -> usize = Self::hash_with_seed_heap_constant);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut HoleyFloat64Constant, *mut HoleyFloat64Constant>: hash_with_seed(this: Self, ptr: *mut HoleyFloat64Constant, seed: usize) -> usize = Self::hash_with_seed_holey_float64_constant);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut HoleyFloat64IsUndefinedOrHole, *mut HoleyFloat64IsUndefinedOrHole>: hash_with_seed(this: Self, ptr: *mut HoleyFloat64IsUndefinedOrHole, seed: usize) -> usize = Self::hash_with_seed_holey_float64_is_undefined_or_hole);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut HoleyFloat64ToTagged, *mut HoleyFloat64ToTagged>: hash_with_seed(this: Self, ptr: *mut HoleyFloat64ToTagged, seed: usize) -> usize = Self::hash_with_seed_holey_float64_to_tagged);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Identity, *mut Identity>: hash_with_seed(this: Self, ptr: *mut Identity, seed: usize) -> usize = Self::hash_with_seed_identity);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut InitialValue, *mut InitialValue>: hash_with_seed(this: Self, ptr: *mut InitialValue, seed: usize) -> usize = Self::hash_with_seed_initial_value);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut InlinedAllocation, *mut InlinedAllocation>: hash_with_seed(this: Self, ptr: *mut InlinedAllocation, seed: usize) -> usize = Self::hash_with_seed_inlined_allocation);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32AbsWithOverflow, *mut Int32AbsWithOverflow>: hash_with_seed(this: Self, ptr: *mut Int32AbsWithOverflow, seed: usize) -> usize = Self::hash_with_seed_int32_abs_with_overflow);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32Add, *mut Int32Add>: hash_with_seed(this: Self, ptr: *mut Int32Add, seed: usize) -> usize = Self::hash_with_seed_int32_add);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32AddWithOverflow, *mut Int32AddWithOverflow>: hash_with_seed(this: Self, ptr: *mut Int32AddWithOverflow, seed: usize) -> usize = Self::hash_with_seed_int32_add_with_overflow);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32BitwiseAnd, *mut Int32BitwiseAnd>: hash_with_seed(this: Self, ptr: *mut Int32BitwiseAnd, seed: usize) -> usize = Self::hash_with_seed_int32_bitwise_and);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32BitwiseNot, *mut Int32BitwiseNot>: hash_with_seed(this: Self, ptr: *mut Int32BitwiseNot, seed: usize) -> usize = Self::hash_with_seed_int32_bitwise_not);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32BitwiseOr, *mut Int32BitwiseOr>: hash_with_seed(this: Self, ptr: *mut Int32BitwiseOr, seed: usize) -> usize = Self::hash_with_seed_int32_bitwise_or);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32BitwiseXor, *mut Int32BitwiseXor>: hash_with_seed(this: Self, ptr: *mut Int32BitwiseXor, seed: usize) -> usize = Self::hash_with_seed_int32_bitwise_xor);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32Compare, *mut Int32Compare>: hash_with_seed(this: Self, ptr: *mut Int32Compare, seed: usize) -> usize = Self::hash_with_seed_int32_compare);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32Constant, *mut Int32Constant>: hash_with_seed(this: Self, ptr: *mut Int32Constant, seed: usize) -> usize = Self::hash_with_seed_int32_constant);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32CountLeadingZeros, *mut Int32CountLeadingZeros>: hash_with_seed(this: Self, ptr: *mut Int32CountLeadingZeros, seed: usize) -> usize = Self::hash_with_seed_int32_count_leading_zeros);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32Decrement, *mut Int32Decrement>: hash_with_seed(this: Self, ptr: *mut Int32Decrement, seed: usize) -> usize = Self::hash_with_seed_int32_decrement);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32DecrementWithOverflow, *mut Int32DecrementWithOverflow>: hash_with_seed(this: Self, ptr: *mut Int32DecrementWithOverflow, seed: usize) -> usize = Self::hash_with_seed_int32_decrement_with_overflow);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32Divide, *mut Int32Divide>: hash_with_seed(this: Self, ptr: *mut Int32Divide, seed: usize) -> usize = Self::hash_with_seed_int32_divide);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32DivideWithOverflow, *mut Int32DivideWithOverflow>: hash_with_seed(this: Self, ptr: *mut Int32DivideWithOverflow, seed: usize) -> usize = Self::hash_with_seed_int32_divide_with_overflow);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32Increment, *mut Int32Increment>: hash_with_seed(this: Self, ptr: *mut Int32Increment, seed: usize) -> usize = Self::hash_with_seed_int32_increment);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32IncrementWithOverflow, *mut Int32IncrementWithOverflow>: hash_with_seed(this: Self, ptr: *mut Int32IncrementWithOverflow, seed: usize) -> usize = Self::hash_with_seed_int32_increment_with_overflow);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32ModulusWithOverflow, *mut Int32ModulusWithOverflow>: hash_with_seed(this: Self, ptr: *mut Int32ModulusWithOverflow, seed: usize) -> usize = Self::hash_with_seed_int32_modulus_with_overflow);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32Multiply, *mut Int32Multiply>: hash_with_seed(this: Self, ptr: *mut Int32Multiply, seed: usize) -> usize = Self::hash_with_seed_int32_multiply);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32MultiplyOverflownBits, *mut Int32MultiplyOverflownBits>: hash_with_seed(this: Self, ptr: *mut Int32MultiplyOverflownBits, seed: usize) -> usize = Self::hash_with_seed_int32_multiply_overflown_bits);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32MultiplyWithOverflow, *mut Int32MultiplyWithOverflow>: hash_with_seed(this: Self, ptr: *mut Int32MultiplyWithOverflow, seed: usize) -> usize = Self::hash_with_seed_int32_multiply_with_overflow);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32NegateWithOverflow, *mut Int32NegateWithOverflow>: hash_with_seed(this: Self, ptr: *mut Int32NegateWithOverflow, seed: usize) -> usize = Self::hash_with_seed_int32_negate_with_overflow);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32ShiftLeft, *mut Int32ShiftLeft>: hash_with_seed(this: Self, ptr: *mut Int32ShiftLeft, seed: usize) -> usize = Self::hash_with_seed_int32_shift_left);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32ShiftRight, *mut Int32ShiftRight>: hash_with_seed(this: Self, ptr: *mut Int32ShiftRight, seed: usize) -> usize = Self::hash_with_seed_int32_shift_right);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32ShiftRightLogical, *mut Int32ShiftRightLogical>: hash_with_seed(this: Self, ptr: *mut Int32ShiftRightLogical, seed: usize) -> usize = Self::hash_with_seed_int32_shift_right_logical);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32Subtract, *mut Int32Subtract>: hash_with_seed(this: Self, ptr: *mut Int32Subtract, seed: usize) -> usize = Self::hash_with_seed_int32_subtract);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32SubtractWithOverflow, *mut Int32SubtractWithOverflow>: hash_with_seed(this: Self, ptr: *mut Int32SubtractWithOverflow, seed: usize) -> usize = Self::hash_with_seed_int32_subtract_with_overflow);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32ToBoolean, *mut Int32ToBoolean>: hash_with_seed(this: Self, ptr: *mut Int32ToBoolean, seed: usize) -> usize = Self::hash_with_seed_int32_to_boolean);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32ToNumber, *mut Int32ToNumber>: hash_with_seed(this: Self, ptr: *mut Int32ToNumber, seed: usize) -> usize = Self::hash_with_seed_int32_to_number);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32ToString, *mut Int32ToString>: hash_with_seed(this: Self, ptr: *mut Int32ToString, seed: usize) -> usize = Self::hash_with_seed_int32_to_string);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Int32ToUint8Clamped, *mut Int32ToUint8Clamped>: hash_with_seed(this: Self, ptr: *mut Int32ToUint8Clamped, seed: usize) -> usize = Self::hash_with_seed_int32_to_uint8_clamped);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut IntPtrConstant, *mut IntPtrConstant>: hash_with_seed(this: Self, ptr: *mut IntPtrConstant, seed: usize) -> usize = Self::hash_with_seed_int_ptr_constant);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut IntPtrToBoolean, *mut IntPtrToBoolean>: hash_with_seed(this: Self, ptr: *mut IntPtrToBoolean, seed: usize) -> usize = Self::hash_with_seed_int_ptr_to_boolean);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut IntPtrToNumber, *mut IntPtrToNumber>: hash_with_seed(this: Self, ptr: *mut IntPtrToNumber, seed: usize) -> usize = Self::hash_with_seed_int_ptr_to_number);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Jump, *mut Jump>: hash_with_seed(this: Self, ptr: *mut Jump, seed: usize) -> usize = Self::hash_with_seed_jump);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut JumpLoop, *mut JumpLoop>: hash_with_seed(this: Self, ptr: *mut JumpLoop, seed: usize) -> usize = Self::hash_with_seed_jump_loop);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadContextSlot, *mut LoadContextSlot>: hash_with_seed(this: Self, ptr: *mut LoadContextSlot, seed: usize) -> usize = Self::hash_with_seed_load_context_slot);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadContextSlotNoCells, *mut LoadContextSlotNoCells>: hash_with_seed(this: Self, ptr: *mut LoadContextSlotNoCells, seed: usize) -> usize = Self::hash_with_seed_load_context_slot_no_cells);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadDataViewByteLength, *mut LoadDataViewByteLength>: hash_with_seed(this: Self, ptr: *mut LoadDataViewByteLength, seed: usize) -> usize = Self::hash_with_seed_load_data_view_byte_length);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadDataViewDataPointer, *mut LoadDataViewDataPointer>: hash_with_seed(this: Self, ptr: *mut LoadDataViewDataPointer, seed: usize) -> usize = Self::hash_with_seed_load_data_view_data_pointer);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadDictionaryField, *mut LoadDictionaryField>: hash_with_seed(this: Self, ptr: *mut LoadDictionaryField, seed: usize) -> usize = Self::hash_with_seed_load_dictionary_field);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadDoubleConstantTypedArrayElement, *mut LoadDoubleConstantTypedArrayElement>: hash_with_seed(this: Self, ptr: *mut LoadDoubleConstantTypedArrayElement, seed: usize) -> usize = Self::hash_with_seed_load_double_constant_typed_array_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadDoubleDataViewElement, *mut LoadDoubleDataViewElement>: hash_with_seed(this: Self, ptr: *mut LoadDoubleDataViewElement, seed: usize) -> usize = Self::hash_with_seed_load_double_data_view_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadDoubleTypedArrayElement, *mut LoadDoubleTypedArrayElement>: hash_with_seed(this: Self, ptr: *mut LoadDoubleTypedArrayElement, seed: usize) -> usize = Self::hash_with_seed_load_double_typed_array_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadEnumCacheLength, *mut LoadEnumCacheLength>: hash_with_seed(this: Self, ptr: *mut LoadEnumCacheLength, seed: usize) -> usize = Self::hash_with_seed_load_enum_cache_length);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadFixedArrayElement, *mut LoadFixedArrayElement>: hash_with_seed(this: Self, ptr: *mut LoadFixedArrayElement, seed: usize) -> usize = Self::hash_with_seed_load_fixed_array_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadFixedDoubleArrayElement, *mut LoadFixedDoubleArrayElement>: hash_with_seed(this: Self, ptr: *mut LoadFixedDoubleArrayElement, seed: usize) -> usize = Self::hash_with_seed_load_fixed_double_array_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadFloat64, *mut LoadFloat64>: hash_with_seed(this: Self, ptr: *mut LoadFloat64, seed: usize) -> usize = Self::hash_with_seed_load_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadGlobal, *mut LoadGlobal>: hash_with_seed(this: Self, ptr: *mut LoadGlobal, seed: usize) -> usize = Self::hash_with_seed_load_global);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadHoleyFixedDoubleArrayElement, *mut LoadHoleyFixedDoubleArrayElement>: hash_with_seed(this: Self, ptr: *mut LoadHoleyFixedDoubleArrayElement, seed: usize) -> usize = Self::hash_with_seed_load_holey_fixed_double_array_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadInt32, *mut LoadInt32>: hash_with_seed(this: Self, ptr: *mut LoadInt32, seed: usize) -> usize = Self::hash_with_seed_load_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadInt32DataViewElement, *mut LoadInt32DataViewElement>: hash_with_seed(this: Self, ptr: *mut LoadInt32DataViewElement, seed: usize) -> usize = Self::hash_with_seed_load_int32_data_view_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadNamedFromSuperGeneric, *mut LoadNamedFromSuperGeneric>: hash_with_seed(this: Self, ptr: *mut LoadNamedFromSuperGeneric, seed: usize) -> usize = Self::hash_with_seed_load_named_from_super_generic);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadNamedGeneric, *mut LoadNamedGeneric>: hash_with_seed(this: Self, ptr: *mut LoadNamedGeneric, seed: usize) -> usize = Self::hash_with_seed_load_named_generic);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadSignedIntConstantTypedArrayElement, *mut LoadSignedIntConstantTypedArrayElement>: hash_with_seed(this: Self, ptr: *mut LoadSignedIntConstantTypedArrayElement, seed: usize) -> usize = Self::hash_with_seed_load_signed_int_constant_typed_array_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadSignedIntTypedArrayElement, *mut LoadSignedIntTypedArrayElement>: hash_with_seed(this: Self, ptr: *mut LoadSignedIntTypedArrayElement, seed: usize) -> usize = Self::hash_with_seed_load_signed_int_typed_array_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadTaggedField, *mut LoadTaggedField>: hash_with_seed(this: Self, ptr: *mut LoadTaggedField, seed: usize) -> usize = Self::hash_with_seed_load_tagged_field);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadTaggedFieldByFieldIndex, *mut LoadTaggedFieldByFieldIndex>: hash_with_seed(this: Self, ptr: *mut LoadTaggedFieldByFieldIndex, seed: usize) -> usize = Self::hash_with_seed_load_tagged_field_by_field_index);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadTypedArrayLength, *mut LoadTypedArrayLength>: hash_with_seed(this: Self, ptr: *mut LoadTypedArrayLength, seed: usize) -> usize = Self::hash_with_seed_load_typed_array_length);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadUint32DataViewElement, *mut LoadUint32DataViewElement>: hash_with_seed(this: Self, ptr: *mut LoadUint32DataViewElement, seed: usize) -> usize = Self::hash_with_seed_load_uint32_data_view_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadUnsignedIntConstantTypedArrayElement, *mut LoadUnsignedIntConstantTypedArrayElement>: hash_with_seed(this: Self, ptr: *mut LoadUnsignedIntConstantTypedArrayElement, seed: usize) -> usize = Self::hash_with_seed_load_unsigned_int_constant_typed_array_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LoadUnsignedIntTypedArrayElement, *mut LoadUnsignedIntTypedArrayElement>: hash_with_seed(this: Self, ptr: *mut LoadUnsignedIntTypedArrayElement, seed: usize) -> usize = Self::hash_with_seed_load_unsigned_int_typed_array_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut LogicalNot, *mut LogicalNot>: hash_with_seed(this: Self, ptr: *mut LogicalNot, seed: usize) -> usize = Self::hash_with_seed_logical_not);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut MajorGCForCompilerTesting, *mut MajorGCForCompilerTesting>: hash_with_seed(this: Self, ptr: *mut MajorGCForCompilerTesting, seed: usize) -> usize = Self::hash_with_seed_major_gc_for_compiler_testing);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut MapPrototypeGet, *mut MapPrototypeGet>: hash_with_seed(this: Self, ptr: *mut MapPrototypeGet, seed: usize) -> usize = Self::hash_with_seed_map_prototype_get);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut MapPrototypeGetInt32Key, *mut MapPrototypeGetInt32Key>: hash_with_seed(this: Self, ptr: *mut MapPrototypeGetInt32Key, seed: usize) -> usize = Self::hash_with_seed_map_prototype_get_int32_key);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut MaybeGrowFastElements, *mut MaybeGrowFastElements>: hash_with_seed(this: Self, ptr: *mut MaybeGrowFastElements, seed: usize) -> usize = Self::hash_with_seed_maybe_grow_fast_elements);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut MigrateMapIfNeeded, *mut MigrateMapIfNeeded>: hash_with_seed(this: Self, ptr: *mut MigrateMapIfNeeded, seed: usize) -> usize = Self::hash_with_seed_migrate_map_if_needed);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut NewConsString, *mut NewConsString>: hash_with_seed(this: Self, ptr: *mut NewConsString, seed: usize) -> usize = Self::hash_with_seed_new_cons_string);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut NumberToString, *mut NumberToString>: hash_with_seed(this: Self, ptr: *mut NumberToString, seed: usize) -> usize = Self::hash_with_seed_number_to_string);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ObjectIsArray, *mut ObjectIsArray>: hash_with_seed(this: Self, ptr: *mut ObjectIsArray, seed: usize) -> usize = Self::hash_with_seed_object_is_array);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Phi, *mut Phi>: hash_with_seed(this: Self, ptr: *mut Phi, seed: usize) -> usize = Self::hash_with_seed_phi);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ProcessWasmArgument, *mut ProcessWasmArgument>: hash_with_seed(this: Self, ptr: *mut ProcessWasmArgument, seed: usize) -> usize = Self::hash_with_seed_process_wasm_argument);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ReduceInterruptBudgetForLoop, *mut ReduceInterruptBudgetForLoop>: hash_with_seed(this: Self, ptr: *mut ReduceInterruptBudgetForLoop, seed: usize) -> usize = Self::hash_with_seed_reduce_interrupt_budget_for_loop);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ReduceInterruptBudgetForReturn, *mut ReduceInterruptBudgetForReturn>: hash_with_seed(this: Self, ptr: *mut ReduceInterruptBudgetForReturn, seed: usize) -> usize = Self::hash_with_seed_reduce_interrupt_budget_for_return);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut RegisterInput, *mut RegisterInput>: hash_with_seed(this: Self, ptr: *mut RegisterInput, seed: usize) -> usize = Self::hash_with_seed_register_input);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut RestLength, *mut RestLength>: hash_with_seed(this: Self, ptr: *mut RestLength, seed: usize) -> usize = Self::hash_with_seed_rest_length);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Retain, *mut Retain>: hash_with_seed(this: Self, ptr: *mut Retain, seed: usize) -> usize = Self::hash_with_seed_retain);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Return, *mut Return>: hash_with_seed(this: Self, ptr: *mut Return, seed: usize) -> usize = Self::hash_with_seed_return);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ReturnedValue, *mut ReturnedValue>: hash_with_seed(this: Self, ptr: *mut ReturnedValue, seed: usize) -> usize = Self::hash_with_seed_returned_value);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut RootConstant, *mut RootConstant>: hash_with_seed(this: Self, ptr: *mut RootConstant, seed: usize) -> usize = Self::hash_with_seed_root_constant);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut SetContinuationPreservedEmbedderData, *mut SetContinuationPreservedEmbedderData>: hash_with_seed(this: Self, ptr: *mut SetContinuationPreservedEmbedderData, seed: usize) -> usize = Self::hash_with_seed_set_continuation_preserved_embedder_data);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut SetKeyedGeneric, *mut SetKeyedGeneric>: hash_with_seed(this: Self, ptr: *mut SetKeyedGeneric, seed: usize) -> usize = Self::hash_with_seed_set_keyed_generic);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut SetNamedGeneric, *mut SetNamedGeneric>: hash_with_seed(this: Self, ptr: *mut SetNamedGeneric, seed: usize) -> usize = Self::hash_with_seed_set_named_generic);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut SetPendingMessage, *mut SetPendingMessage>: hash_with_seed(this: Self, ptr: *mut SetPendingMessage, seed: usize) -> usize = Self::hash_with_seed_set_pending_message);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut SetPrototypeHas, *mut SetPrototypeHas>: hash_with_seed(this: Self, ptr: *mut SetPrototypeHas, seed: usize) -> usize = Self::hash_with_seed_set_prototype_has);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut SmiConstant, *mut SmiConstant>: hash_with_seed(this: Self, ptr: *mut SmiConstant, seed: usize) -> usize = Self::hash_with_seed_smi_constant);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut SmiToString, *mut SmiToString>: hash_with_seed(this: Self, ptr: *mut SmiToString, seed: usize) -> usize = Self::hash_with_seed_smi_to_string);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreContextSlotWithWriteBarrier, *mut StoreContextSlotWithWriteBarrier>: hash_with_seed(this: Self, ptr: *mut StoreContextSlotWithWriteBarrier, seed: usize) -> usize = Self::hash_with_seed_store_context_slot_with_write_barrier);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreDoubleConstantTypedArrayElement, *mut StoreDoubleConstantTypedArrayElement>: hash_with_seed(this: Self, ptr: *mut StoreDoubleConstantTypedArrayElement, seed: usize) -> usize = Self::hash_with_seed_store_double_constant_typed_array_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreDoubleDataViewElement, *mut StoreDoubleDataViewElement>: hash_with_seed(this: Self, ptr: *mut StoreDoubleDataViewElement, seed: usize) -> usize = Self::hash_with_seed_store_double_data_view_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreDoubleTypedArrayElement, *mut StoreDoubleTypedArrayElement>: hash_with_seed(this: Self, ptr: *mut StoreDoubleTypedArrayElement, seed: usize) -> usize = Self::hash_with_seed_store_double_typed_array_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreFixedArrayElementNoWriteBarrier, *mut StoreFixedArrayElementNoWriteBarrier>: hash_with_seed(this: Self, ptr: *mut StoreFixedArrayElementNoWriteBarrier, seed: usize) -> usize = Self::hash_with_seed_store_fixed_array_element_no_write_barrier);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreFixedArrayElementWithWriteBarrier, *mut StoreFixedArrayElementWithWriteBarrier>: hash_with_seed(this: Self, ptr: *mut StoreFixedArrayElementWithWriteBarrier, seed: usize) -> usize = Self::hash_with_seed_store_fixed_array_element_with_write_barrier);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreFixedDoubleArrayElement, *mut StoreFixedDoubleArrayElement>: hash_with_seed(this: Self, ptr: *mut StoreFixedDoubleArrayElement, seed: usize) -> usize = Self::hash_with_seed_store_fixed_double_array_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreFixedDoubleArrayHole, *mut StoreFixedDoubleArrayHole>: hash_with_seed(this: Self, ptr: *mut StoreFixedDoubleArrayHole, seed: usize) -> usize = Self::hash_with_seed_store_fixed_double_array_hole);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreFixedHoleyDoubleArrayElement, *mut StoreFixedHoleyDoubleArrayElement>: hash_with_seed(this: Self, ptr: *mut StoreFixedHoleyDoubleArrayElement, seed: usize) -> usize = Self::hash_with_seed_store_fixed_holey_double_array_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreFloat64, *mut StoreFloat64>: hash_with_seed(this: Self, ptr: *mut StoreFloat64, seed: usize) -> usize = Self::hash_with_seed_store_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreFloat64ContextCell, *mut StoreFloat64ContextCell>: hash_with_seed(this: Self, ptr: *mut StoreFloat64ContextCell, seed: usize) -> usize = Self::hash_with_seed_store_float64_context_cell);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreGlobal, *mut StoreGlobal>: hash_with_seed(this: Self, ptr: *mut StoreGlobal, seed: usize) -> usize = Self::hash_with_seed_store_global);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreInArrayLiteralGeneric, *mut StoreInArrayLiteralGeneric>: hash_with_seed(this: Self, ptr: *mut StoreInArrayLiteralGeneric, seed: usize) -> usize = Self::hash_with_seed_store_in_array_literal_generic);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreInt32, *mut StoreInt32>: hash_with_seed(this: Self, ptr: *mut StoreInt32, seed: usize) -> usize = Self::hash_with_seed_store_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreInt32ContextCell, *mut StoreInt32ContextCell>: hash_with_seed(this: Self, ptr: *mut StoreInt32ContextCell, seed: usize) -> usize = Self::hash_with_seed_store_int32_context_cell);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreInt32DataViewElement, *mut StoreInt32DataViewElement>: hash_with_seed(this: Self, ptr: *mut StoreInt32DataViewElement, seed: usize) -> usize = Self::hash_with_seed_store_int32_data_view_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreIntConstantTypedArrayElement, *mut StoreIntConstantTypedArrayElement>: hash_with_seed(this: Self, ptr: *mut StoreIntConstantTypedArrayElement, seed: usize) -> usize = Self::hash_with_seed_store_int_constant_typed_array_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreIntTypedArrayElement, *mut StoreIntTypedArrayElement>: hash_with_seed(this: Self, ptr: *mut StoreIntTypedArrayElement, seed: usize) -> usize = Self::hash_with_seed_store_int_typed_array_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreMap, *mut StoreMap>: hash_with_seed(this: Self, ptr: *mut StoreMap, seed: usize) -> usize = Self::hash_with_seed_store_map);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreSmiContextCell, *mut StoreSmiContextCell>: hash_with_seed(this: Self, ptr: *mut StoreSmiContextCell, seed: usize) -> usize = Self::hash_with_seed_store_smi_context_cell);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreTaggedFieldNoWriteBarrier, *mut StoreTaggedFieldNoWriteBarrier>: hash_with_seed(this: Self, ptr: *mut StoreTaggedFieldNoWriteBarrier, seed: usize) -> usize = Self::hash_with_seed_store_tagged_field_no_write_barrier);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreTaggedFieldWithWriteBarrier, *mut StoreTaggedFieldWithWriteBarrier>: hash_with_seed(this: Self, ptr: *mut StoreTaggedFieldWithWriteBarrier, seed: usize) -> usize = Self::hash_with_seed_store_tagged_field_with_write_barrier);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StoreTrustedPointerFieldWithWriteBarrier, *mut StoreTrustedPointerFieldWithWriteBarrier>: hash_with_seed(this: Self, ptr: *mut StoreTrustedPointerFieldWithWriteBarrier, seed: usize) -> usize = Self::hash_with_seed_store_trusted_pointer_field_with_write_barrier);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StringAt, *mut StringAt>: hash_with_seed(this: Self, ptr: *mut StringAt, seed: usize) -> usize = Self::hash_with_seed_string_at);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StringConcat, *mut StringConcat>: hash_with_seed(this: Self, ptr: *mut StringConcat, seed: usize) -> usize = Self::hash_with_seed_string_concat);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StringEqual, *mut StringEqual>: hash_with_seed(this: Self, ptr: *mut StringEqual, seed: usize) -> usize = Self::hash_with_seed_string_equal);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StringIndexOf, *mut StringIndexOf>: hash_with_seed(this: Self, ptr: *mut StringIndexOf, seed: usize) -> usize = Self::hash_with_seed_string_index_of);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StringLength, *mut StringLength>: hash_with_seed(this: Self, ptr: *mut StringLength, seed: usize) -> usize = Self::hash_with_seed_string_length);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StringLocaleCompareIntl, *mut StringLocaleCompareIntl>: hash_with_seed(this: Self, ptr: *mut StringLocaleCompareIntl, seed: usize) -> usize = Self::hash_with_seed_string_locale_compare_intl);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StringSlice, *mut StringSlice>: hash_with_seed(this: Self, ptr: *mut StringSlice, seed: usize) -> usize = Self::hash_with_seed_string_slice);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut StringSubstring, *mut StringSubstring>: hash_with_seed(this: Self, ptr: *mut StringSubstring, seed: usize) -> usize = Self::hash_with_seed_string_substring);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Switch, *mut Switch>: hash_with_seed(this: Self, ptr: *mut Switch, seed: usize) -> usize = Self::hash_with_seed_switch);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TaggedCountLeadingZeros, *mut TaggedCountLeadingZeros>: hash_with_seed(this: Self, ptr: *mut TaggedCountLeadingZeros, seed: usize) -> usize = Self::hash_with_seed_tagged_count_leading_zeros);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TaggedEqual, *mut TaggedEqual>: hash_with_seed(this: Self, ptr: *mut TaggedEqual, seed: usize) -> usize = Self::hash_with_seed_tagged_equal);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TaggedIndexConstant, *mut TaggedIndexConstant>: hash_with_seed(this: Self, ptr: *mut TaggedIndexConstant, seed: usize) -> usize = Self::hash_with_seed_tagged_index_constant);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TaggedNotEqual, *mut TaggedNotEqual>: hash_with_seed(this: Self, ptr: *mut TaggedNotEqual, seed: usize) -> usize = Self::hash_with_seed_tagged_not_equal);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TestInstanceOf, *mut TestInstanceOf>: hash_with_seed(this: Self, ptr: *mut TestInstanceOf, seed: usize) -> usize = Self::hash_with_seed_test_instance_of);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TestTypeOf, *mut TestTypeOf>: hash_with_seed(this: Self, ptr: *mut TestTypeOf, seed: usize) -> usize = Self::hash_with_seed_test_type_of);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TestUndetectable, *mut TestUndetectable>: hash_with_seed(this: Self, ptr: *mut TestUndetectable, seed: usize) -> usize = Self::hash_with_seed_test_undetectable);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Throw, *mut Throw>: hash_with_seed(this: Self, ptr: *mut Throw, seed: usize) -> usize = Self::hash_with_seed_throw);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ThrowIfNotCallable, *mut ThrowIfNotCallable>: hash_with_seed(this: Self, ptr: *mut ThrowIfNotCallable, seed: usize) -> usize = Self::hash_with_seed_throw_if_not_callable);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ThrowIfNotSuperConstructor, *mut ThrowIfNotSuperConstructor>: hash_with_seed(this: Self, ptr: *mut ThrowIfNotSuperConstructor, seed: usize) -> usize = Self::hash_with_seed_throw_if_not_super_constructor);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ThrowReferenceErrorIfTdzHole, *mut ThrowReferenceErrorIfTdzHole>: hash_with_seed(this: Self, ptr: *mut ThrowReferenceErrorIfTdzHole, seed: usize) -> usize = Self::hash_with_seed_throw_reference_error_if_tdz_hole);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ThrowSuperAlreadyCalledIfNotTdzHole, *mut ThrowSuperAlreadyCalledIfNotTdzHole>: hash_with_seed(this: Self, ptr: *mut ThrowSuperAlreadyCalledIfNotTdzHole, seed: usize) -> usize = Self::hash_with_seed_throw_super_already_called_if_not_tdz_hole);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ThrowSuperNotCalledIfTdzHole, *mut ThrowSuperNotCalledIfTdzHole>: hash_with_seed(this: Self, ptr: *mut ThrowSuperNotCalledIfTdzHole, seed: usize) -> usize = Self::hash_with_seed_throw_super_not_called_if_tdz_hole);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ToBoolean, *mut ToBoolean>: hash_with_seed(this: Self, ptr: *mut ToBoolean, seed: usize) -> usize = Self::hash_with_seed_to_boolean);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ToBooleanLogicalNot, *mut ToBooleanLogicalNot>: hash_with_seed(this: Self, ptr: *mut ToBooleanLogicalNot, seed: usize) -> usize = Self::hash_with_seed_to_boolean_logical_not);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ToName, *mut ToName>: hash_with_seed(this: Self, ptr: *mut ToName, seed: usize) -> usize = Self::hash_with_seed_to_name);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ToNumberOrNumeric, *mut ToNumberOrNumeric>: hash_with_seed(this: Self, ptr: *mut ToNumberOrNumeric, seed: usize) -> usize = Self::hash_with_seed_to_number_or_numeric);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ToObject, *mut ToObject>: hash_with_seed(this: Self, ptr: *mut ToObject, seed: usize) -> usize = Self::hash_with_seed_to_object);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut ToString, *mut ToString>: hash_with_seed(this: Self, ptr: *mut ToString, seed: usize) -> usize = Self::hash_with_seed_to_string);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TransitionAndStoreArrayElement, *mut TransitionAndStoreArrayElement>: hash_with_seed(this: Self, ptr: *mut TransitionAndStoreArrayElement, seed: usize) -> usize = Self::hash_with_seed_transition_and_store_array_element);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TransitionElementsKind, *mut TransitionElementsKind>: hash_with_seed(this: Self, ptr: *mut TransitionElementsKind, seed: usize) -> usize = Self::hash_with_seed_transition_elements_kind);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TransitionElementsKindOrCheckMap, *mut TransitionElementsKindOrCheckMap>: hash_with_seed(this: Self, ptr: *mut TransitionElementsKindOrCheckMap, seed: usize) -> usize = Self::hash_with_seed_transition_elements_kind_or_check_map);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Trap, *mut Trap>: hash_with_seed(this: Self, ptr: *mut Trap, seed: usize) -> usize = Self::hash_with_seed_trap);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TruncateCheckedNumberAsSafeIntToInt32, *mut TruncateCheckedNumberAsSafeIntToInt32>: hash_with_seed(this: Self, ptr: *mut TruncateCheckedNumberAsSafeIntToInt32, seed: usize) -> usize = Self::hash_with_seed_truncate_checked_number_as_safe_int_to_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TruncateCheckedNumberOrOddballToInt32, *mut TruncateCheckedNumberOrOddballToInt32>: hash_with_seed(this: Self, ptr: *mut TruncateCheckedNumberOrOddballToInt32, seed: usize) -> usize = Self::hash_with_seed_truncate_checked_number_or_oddball_to_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TruncateFloat64AsSafeIntToInt32, *mut TruncateFloat64AsSafeIntToInt32>: hash_with_seed(this: Self, ptr: *mut TruncateFloat64AsSafeIntToInt32, seed: usize) -> usize = Self::hash_with_seed_truncate_float64_as_safe_int_to_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TruncateFloat64ToInt32, *mut TruncateFloat64ToInt32>: hash_with_seed(this: Self, ptr: *mut TruncateFloat64ToInt32, seed: usize) -> usize = Self::hash_with_seed_truncate_float64_to_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TruncateHoleyFloat64AsSafeIntToInt32, *mut TruncateHoleyFloat64AsSafeIntToInt32>: hash_with_seed(this: Self, ptr: *mut TruncateHoleyFloat64AsSafeIntToInt32, seed: usize) -> usize = Self::hash_with_seed_truncate_holey_float64_as_safe_int_to_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TruncateHoleyFloat64ToInt32, *mut TruncateHoleyFloat64ToInt32>: hash_with_seed(this: Self, ptr: *mut TruncateHoleyFloat64ToInt32, seed: usize) -> usize = Self::hash_with_seed_truncate_holey_float64_to_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TruncateUint32ToInt32, *mut TruncateUint32ToInt32>: hash_with_seed(this: Self, ptr: *mut TruncateUint32ToInt32, seed: usize) -> usize = Self::hash_with_seed_truncate_uint32_to_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TruncateUnsafeNumberAsSafeIntToInt32, *mut TruncateUnsafeNumberAsSafeIntToInt32>: hash_with_seed(this: Self, ptr: *mut TruncateUnsafeNumberAsSafeIntToInt32, seed: usize) -> usize = Self::hash_with_seed_truncate_unsafe_number_as_safe_int_to_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TruncateUnsafeNumberOrOddballToInt32, *mut TruncateUnsafeNumberOrOddballToInt32>: hash_with_seed(this: Self, ptr: *mut TruncateUnsafeNumberOrOddballToInt32, seed: usize) -> usize = Self::hash_with_seed_truncate_unsafe_number_or_oddball_to_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TrustedConstant, *mut TrustedConstant>: hash_with_seed(this: Self, ptr: *mut TrustedConstant, seed: usize) -> usize = Self::hash_with_seed_trusted_constant);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut TurbofanStaticAssert, *mut TurbofanStaticAssert>: hash_with_seed(this: Self, ptr: *mut TurbofanStaticAssert, seed: usize) -> usize = Self::hash_with_seed_turbofan_static_assert);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Uint32Constant, *mut Uint32Constant>: hash_with_seed(this: Self, ptr: *mut Uint32Constant, seed: usize) -> usize = Self::hash_with_seed_uint32_constant);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Uint32ToNumber, *mut Uint32ToNumber>: hash_with_seed(this: Self, ptr: *mut Uint32ToNumber, seed: usize) -> usize = Self::hash_with_seed_uint32_to_number);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut Uint32ToUint8Clamped, *mut Uint32ToUint8Clamped>: hash_with_seed(this: Self, ptr: *mut Uint32ToUint8Clamped, seed: usize) -> usize = Self::hash_with_seed_uint32_to_uint8_clamped);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut UnsafeFloat64ToHoleyFloat64, *mut UnsafeFloat64ToHoleyFloat64>: hash_with_seed(this: Self, ptr: *mut UnsafeFloat64ToHoleyFloat64, seed: usize) -> usize = Self::hash_with_seed_unsafe_float64_to_holey_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut UnsafeFloat64ToInt32, *mut UnsafeFloat64ToInt32>: hash_with_seed(this: Self, ptr: *mut UnsafeFloat64ToInt32, seed: usize) -> usize = Self::hash_with_seed_unsafe_float64_to_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut UnsafeHoleyFloat64ToFloat64, *mut UnsafeHoleyFloat64ToFloat64>: hash_with_seed(this: Self, ptr: *mut UnsafeHoleyFloat64ToFloat64, seed: usize) -> usize = Self::hash_with_seed_unsafe_holey_float64_to_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut UnsafeHoleyFloat64ToInt32, *mut UnsafeHoleyFloat64ToInt32>: hash_with_seed(this: Self, ptr: *mut UnsafeHoleyFloat64ToInt32, seed: usize) -> usize = Self::hash_with_seed_unsafe_holey_float64_to_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut UnsafeInt32ToUint32, *mut UnsafeInt32ToUint32>: hash_with_seed(this: Self, ptr: *mut UnsafeInt32ToUint32, seed: usize) -> usize = Self::hash_with_seed_unsafe_int32_to_uint32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut UnsafeNumberOrOddballToFloat64, *mut UnsafeNumberOrOddballToFloat64>: hash_with_seed(this: Self, ptr: *mut UnsafeNumberOrOddballToFloat64, seed: usize) -> usize = Self::hash_with_seed_unsafe_number_or_oddball_to_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut UnsafeNumberOrOddballToHoleyFloat64, *mut UnsafeNumberOrOddballToHoleyFloat64>: hash_with_seed(this: Self, ptr: *mut UnsafeNumberOrOddballToHoleyFloat64, seed: usize) -> usize = Self::hash_with_seed_unsafe_number_or_oddball_to_holey_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut UnsafeNumberToFloat64, *mut UnsafeNumberToFloat64>: hash_with_seed(this: Self, ptr: *mut UnsafeNumberToFloat64, seed: usize) -> usize = Self::hash_with_seed_unsafe_number_to_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut UnsafeSmiTagFloat64, *mut UnsafeSmiTagFloat64>: hash_with_seed(this: Self, ptr: *mut UnsafeSmiTagFloat64, seed: usize) -> usize = Self::hash_with_seed_unsafe_smi_tag_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut UnsafeSmiTagHoleyFloat64, *mut UnsafeSmiTagHoleyFloat64>: hash_with_seed(this: Self, ptr: *mut UnsafeSmiTagHoleyFloat64, seed: usize) -> usize = Self::hash_with_seed_unsafe_smi_tag_holey_float64);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut UnsafeSmiTagInt32, *mut UnsafeSmiTagInt32>: hash_with_seed(this: Self, ptr: *mut UnsafeSmiTagInt32, seed: usize) -> usize = Self::hash_with_seed_unsafe_smi_tag_int32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut UnsafeSmiTagIntPtr, *mut UnsafeSmiTagIntPtr>: hash_with_seed(this: Self, ptr: *mut UnsafeSmiTagIntPtr, seed: usize) -> usize = Self::hash_with_seed_unsafe_smi_tag_int_ptr);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut UnsafeSmiTagUint32, *mut UnsafeSmiTagUint32>: hash_with_seed(this: Self, ptr: *mut UnsafeSmiTagUint32, seed: usize) -> usize = Self::hash_with_seed_unsafe_smi_tag_uint32);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut UnsafeSmiUntag, *mut UnsafeSmiUntag>: hash_with_seed(this: Self, ptr: *mut UnsafeSmiUntag, seed: usize) -> usize = Self::hash_with_seed_unsafe_smi_untag);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut UnwrapStringWrapper, *mut UnwrapStringWrapper>: hash_with_seed(this: Self, ptr: *mut UnwrapStringWrapper, seed: usize) -> usize = Self::hash_with_seed_unwrap_string_wrapper);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut UpdateJSArrayLength, *mut UpdateJSArrayLength>: hash_with_seed(this: Self, ptr: *mut UpdateJSArrayLength, seed: usize) -> usize = Self::hash_with_seed_update_js_array_length);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut VirtualObject, *mut VirtualObject>: hash_with_seed(this: Self, ptr: *mut VirtualObject, seed: usize) -> usize = Self::hash_with_seed_ptr::<VirtualObject>);
rt::forward!(HashEqHash<*mut ValueNode> as HashWithSeed_2<*mut Phi, *mut Phi>: hash_with_seed(this: Self, ptr: *mut Phi, seed: usize) -> usize = Self::hash_with_seed_ptr::<Phi>);
rt::forward!(HashEqHash<*mut NodeBase> as HashWithSeed_2<*mut WeakMapPrototypeGet, *mut WeakMapPrototypeGet>: hash_with_seed(this: Self, ptr: *mut WeakMapPrototypeGet, seed: usize) -> usize = Self::hash_with_seed_weak_map_prototype_get);

impl<T: Copy> CallWithValue<*const T, *const T> for HashEqEq<*const T> {
    #[inline(always)]
    unsafe fn call(this: Self, a: *const T, b: *const T) -> bool { HashEqEq::<*const T>::call_ptr(this, a, b) }
}

rt::forward!(HashEqEq<*const HeapObjectHeader> as CallWithValue<*const HeapObjectHeader, *mut HeapObjectHeader>: call(this: Self, a: *const HeapObjectHeader, b: *mut HeapObjectHeader) -> bool = Self::call);
#[cfg(feature = "redline")]
rt::forward!(HashEqEq<*const Binding> as CallWithValue<*const Binding, *mut Binding>: call(this: Self, a: *const Binding, b: *mut Binding) -> bool = Self::call);
#[cfg(feature = "redline")]
rt::forward!(HashEqEq<*const Node> as CallWithValue<*const Node, *mut Node>: call(this: Self, a: *const Node, b: *mut Node) -> bool = Self::call);
#[cfg(feature = "redline")]
rt::forward!(HashEqEq<*const Node> as CallWithValue<*const Node, *mut Identifier>: call(this: Self, a: *const Node, b: *mut Identifier) -> bool = Self::call_identifier);
rt::forward!(HashEqEq<*mut BasePage> as CallWithValue<*mut BasePage, *mut BasePage>: call(this: Self, a: *mut BasePage, b: *mut BasePage) -> bool = Self::call::<BasePage>);
rt::forward!(HashEqEq<*mut HeapObjectHeader> as CallWithValue<*mut HeapObjectHeader, *mut HeapObjectHeader>: call(this: Self, a: *mut HeapObjectHeader, b: *mut HeapObjectHeader) -> bool = Self::call::<HeapObjectHeader>);
#[cfg(feature = "unittests")]
rt::forward!(HashEqEq<*mut DFAState> as CallWithValue<*mut DFAState, *mut DFAState>: call(this: Self, a: *mut DFAState, b: *mut DFAState) -> bool = Self::call::<DFAState>);
#[cfg(feature = "unittests")]
rt::forward!(HashEqEq<*mut Regexp> as CallWithValue<*mut Regexp, *mut Regexp>: call(this: Self, a: *mut Regexp, b: *mut Regexp) -> bool = Self::call::<Regexp>);
#[cfg(feature = "redline")]
rt::forward!(HashEqEq<*mut Binding> as CallWithValue<*mut Binding, *mut Binding>: call(this: Self, a: *mut Binding, b: *mut Binding) -> bool = Self::call::<Binding>);
#[cfg(feature = "redline")]
rt::forward!(HashEqEq<*mut Scope> as CallWithValue<*mut Scope, *mut Scope>: call(this: Self, a: *mut Scope, b: *mut Scope) -> bool = Self::call::<Scope>);
rt::forward!(HashEqEq<*mut Isolate> as CallWithValue<*mut Isolate, *mut Isolate>: call(this: Self, a: *mut Isolate, b: *mut Isolate) -> bool = Self::call::<Isolate>);
rt::forward!(HashEqEq<*mut MutablePage> as CallWithValue<*mut MutablePage, *mut MutablePage>: call(this: Self, a: *mut MutablePage, b: *mut MutablePage) -> bool = Self::call::<MutablePage>);
rt::forward!(HashEqEq<*mut NormalPage> as CallWithValue<*mut NormalPage, *mut NormalPage>: call(this: Self, a: *mut NormalPage, b: *mut NormalPage) -> bool = Self::call::<NormalPage>);
rt::forward!(HashEqEq<*mut Block> as CallWithValue<*mut Block, *mut Block>: call(this: Self, a: *mut Block, b: *mut Block) -> bool = Self::call::<Block>);
rt::forward!(HashEqEq<*mut BasicBlock> as CallWithValue<*mut BasicBlock, *mut BasicBlock>: call(this: Self, a: *mut BasicBlock, b: *mut BasicBlock) -> bool = Self::call::<BasicBlock>);
rt::forward!(HashEqEq<*mut DeoptFrame> as CallWithValue<*mut DeoptFrame, *mut DeoptFrame>: call(this: Self, a: *mut DeoptFrame, b: *mut DeoptFrame) -> bool = Self::call::<DeoptFrame>);
rt::forward!(HashEqEq<*mut InlinedAllocation> as CallWithValue<*mut InlinedAllocation, *mut InlinedAllocation>: call(this: Self, a: *mut InlinedAllocation, b: *mut InlinedAllocation) -> bool = Self::call::<InlinedAllocation>);
rt::forward!(HashEqEq<*mut LoadTaggedField> as CallWithValue<*mut LoadTaggedField, *mut LoadTaggedField>: call(this: Self, a: *mut LoadTaggedField, b: *mut LoadTaggedField) -> bool = Self::call::<LoadTaggedField>);

impl<T: Copy> CallWithValue<*mut T, *mut VirtualObject> for HashEqEq<*mut T> {
    #[inline(always)]
    unsafe fn call(this: Self, a: *mut T, b: *mut VirtualObject) -> bool {
        HashEqEq::<*mut T>::call::<VirtualObject>(this, a, b)
    }
}

rt::forward!(HashEqEq<*mut Phi> as CallWithValue<*mut Phi, *mut Phi>: call(this: Self, a: *mut Phi, b: *mut Phi) -> bool = Self::call::<Phi>);
rt::forward!(HashEqEq<*mut ValueNode> as CallWithValue<*mut ValueNode, *mut Phi>: call(this: Self, a: *mut ValueNode, b: *mut Phi) -> bool = Self::call::<Phi>);
rt::forward!(HashEqEq<*mut ValueNode> as CallWithValue<*mut ValueNode, *mut ValueNode>: call(this: Self, a: *mut ValueNode, b: *mut ValueNode) -> bool = Self::call::<ValueNode>);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Abort>: call(this: Self, a: *mut NodeBase, b: *mut Abort) -> bool = Self::call_abort);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut AllocateElementsArray>: call(this: Self, a: *mut NodeBase, b: *mut AllocateElementsArray) -> bool = Self::call_allocate_elements_array);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut AllocationBlock>: call(this: Self, a: *mut NodeBase, b: *mut AllocationBlock) -> bool = Self::call_allocation_block);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ArgumentsElements>: call(this: Self, a: *mut NodeBase, b: *mut ArgumentsElements) -> bool = Self::call_arguments_elements);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ArgumentsLength>: call(this: Self, a: *mut NodeBase, b: *mut ArgumentsLength) -> bool = Self::call_arguments_length);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut AssertEscapeAnalysisElided>: call(this: Self, a: *mut NodeBase, b: *mut AssertEscapeAnalysisElided) -> bool = Self::call_assert_escape_analysis_elided);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut AssertInt32>: call(this: Self, a: *mut NodeBase, b: *mut AssertInt32) -> bool = Self::call_assert_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut AssertPeeled>: call(this: Self, a: *mut NodeBase, b: *mut AssertPeeled) -> bool = Self::call_assert_peeled);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut AssertRangeFloat64>: call(this: Self, a: *mut NodeBase, b: *mut AssertRangeFloat64) -> bool = Self::call_assert_range_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut AssertRangeInt32>: call(this: Self, a: *mut NodeBase, b: *mut AssertRangeInt32) -> bool = Self::call_assert_range_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut AssumeMap>: call(this: Self, a: *mut NodeBase, b: *mut AssumeMap) -> bool = Self::call_assume_map);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut AssumeType>: call(this: Self, a: *mut NodeBase, b: *mut AssumeType) -> bool = Self::call_assume_type);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BigIntBinaryOperation>: call(this: Self, a: *mut NodeBase, b: *mut BigIntBinaryOperation) -> bool = Self::call_bigint_binary_operation);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BigIntCompare>: call(this: Self, a: *mut NodeBase, b: *mut BigIntCompare) -> bool = Self::call_bigint_compare);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BigIntNegate>: call(this: Self, a: *mut NodeBase, b: *mut BigIntNegate) -> bool = Self::call_bigint_negate);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BranchIfFloat64Compare>: call(this: Self, a: *mut NodeBase, b: *mut BranchIfFloat64Compare) -> bool = Self::call_branch_if_float64_compare);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BranchIfFloat64IsHole>: call(this: Self, a: *mut NodeBase, b: *mut BranchIfFloat64IsHole) -> bool = Self::call_branch_if_float64_is_hole);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BranchIfFloat64IsUndefinedOrHole>: call(this: Self, a: *mut NodeBase, b: *mut BranchIfFloat64IsUndefinedOrHole) -> bool = Self::call_branch_if_float64_is_undefined_or_hole);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BranchIfFloat64ToBooleanTrue>: call(this: Self, a: *mut NodeBase, b: *mut BranchIfFloat64ToBooleanTrue) -> bool = Self::call_branch_if_float64_to_boolean_true);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BranchIfHoleyFloat64ToBooleanTrue>: call(this: Self, a: *mut NodeBase, b: *mut BranchIfHoleyFloat64ToBooleanTrue) -> bool = Self::call_branch_if_holey_float64_to_boolean_true);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BranchIfInt32BitwiseAndNonZero>: call(this: Self, a: *mut NodeBase, b: *mut BranchIfInt32BitwiseAndNonZero) -> bool = Self::call_branch_if_int32_bitwise_and_non_zero);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BranchIfInt32Compare>: call(this: Self, a: *mut NodeBase, b: *mut BranchIfInt32Compare) -> bool = Self::call_branch_if_int32_compare);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BranchIfInt32ToBooleanTrue>: call(this: Self, a: *mut NodeBase, b: *mut BranchIfInt32ToBooleanTrue) -> bool = Self::call_branch_if_int32_to_boolean_true);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BranchIfIntPtrToBooleanTrue>: call(this: Self, a: *mut NodeBase, b: *mut BranchIfIntPtrToBooleanTrue) -> bool = Self::call_branch_if_int_ptr_to_boolean_true);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BranchIfJSReceiver>: call(this: Self, a: *mut NodeBase, b: *mut BranchIfJSReceiver) -> bool = Self::call_branch_if_js_receiver);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BranchIfReferenceEqual>: call(this: Self, a: *mut NodeBase, b: *mut BranchIfReferenceEqual) -> bool = Self::call_branch_if_reference_equal);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BranchIfRootConstant>: call(this: Self, a: *mut NodeBase, b: *mut BranchIfRootConstant) -> bool = Self::call_branch_if_root_constant);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BranchIfSmi>: call(this: Self, a: *mut NodeBase, b: *mut BranchIfSmi) -> bool = Self::call_branch_if_smi);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BranchIfToBooleanTrue>: call(this: Self, a: *mut NodeBase, b: *mut BranchIfToBooleanTrue) -> bool = Self::call_branch_if_to_boolean_true);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BranchIfTypedArrayBounds>: call(this: Self, a: *mut NodeBase, b: *mut BranchIfTypedArrayBounds) -> bool = Self::call_branch_if_typed_array_bounds);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BranchIfUint32Compare>: call(this: Self, a: *mut NodeBase, b: *mut BranchIfUint32Compare) -> bool = Self::call_branch_if_uint32_compare);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BranchIfUndefinedOrNull>: call(this: Self, a: *mut NodeBase, b: *mut BranchIfUndefinedOrNull) -> bool = Self::call_branch_if_undefined_or_null);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BranchIfUndetectable>: call(this: Self, a: *mut NodeBase, b: *mut BranchIfUndetectable) -> bool = Self::call_branch_if_undetectable);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BuiltinStringFromCharCode>: call(this: Self, a: *mut NodeBase, b: *mut BuiltinStringFromCharCode) -> bool = Self::call_builtin_string_from_char_code);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut BuiltinStringPrototypeCharCodeOrCodePointAt>: call(this: Self, a: *mut NodeBase, b: *mut BuiltinStringPrototypeCharCodeOrCodePointAt) -> bool = Self::call_builtin_string_prototype_char_code_or_code_point_at);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Call>: call(this: Self, a: *mut NodeBase, b: *mut Call) -> bool = Self::call_call);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CallBuiltin>: call(this: Self, a: *mut NodeBase, b: *mut CallBuiltin) -> bool = Self::call_call_builtin);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CallForwardVarargs>: call(this: Self, a: *mut NodeBase, b: *mut CallForwardVarargs) -> bool = Self::call_call_forward_varargs);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CallKnownApiFunction>: call(this: Self, a: *mut NodeBase, b: *mut CallKnownApiFunction) -> bool = Self::call_call_known_api_function);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CallKnownBuiltin>: call(this: Self, a: *mut NodeBase, b: *mut CallKnownBuiltin) -> bool = Self::call_call_known_builtin);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CallKnownJSFunction>: call(this: Self, a: *mut NodeBase, b: *mut CallKnownJSFunction) -> bool = Self::call_call_known_js_function);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CallRuntime>: call(this: Self, a: *mut NodeBase, b: *mut CallRuntime) -> bool = Self::call_call_runtime);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CallSelf>: call(this: Self, a: *mut NodeBase, b: *mut CallSelf) -> bool = Self::call_call_self);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CallWithArrayLike>: call(this: Self, a: *mut NodeBase, b: *mut CallWithArrayLike) -> bool = Self::call_call_with_array_like);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CallWithSpread>: call(this: Self, a: *mut NodeBase, b: *mut CallWithSpread) -> bool = Self::call_call_with_spread);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ChangeFloat64ToHoleyFloat64>: call(this: Self, a: *mut NodeBase, b: *mut ChangeFloat64ToHoleyFloat64) -> bool = Self::call_change_float64_to_holey_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ChangeInt32ToFloat64>: call(this: Self, a: *mut NodeBase, b: *mut ChangeInt32ToFloat64) -> bool = Self::call_change_int32_to_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ChangeInt32ToHoleyFloat64>: call(this: Self, a: *mut NodeBase, b: *mut ChangeInt32ToHoleyFloat64) -> bool = Self::call_change_int32_to_holey_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ChangeIntPtrToFloat64>: call(this: Self, a: *mut NodeBase, b: *mut ChangeIntPtrToFloat64) -> bool = Self::call_change_int_ptr_to_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ChangeUint32ToFloat64>: call(this: Self, a: *mut NodeBase, b: *mut ChangeUint32ToFloat64) -> bool = Self::call_change_uint32_to_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ChangeUint32ToHoleyFloat64>: call(this: Self, a: *mut NodeBase, b: *mut ChangeUint32ToHoleyFloat64) -> bool = Self::call_change_uint32_to_holey_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckCacheIndicesNotCleared>: call(this: Self, a: *mut NodeBase, b: *mut CheckCacheIndicesNotCleared) -> bool = Self::call_check_cache_indices_not_cleared);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckConstructResult>: call(this: Self, a: *mut NodeBase, b: *mut CheckConstructResult) -> bool = Self::call_check_construct_result);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckDerivedConstructResult>: call(this: Self, a: *mut NodeBase, b: *mut CheckDerivedConstructResult) -> bool = Self::call_check_derived_construct_result);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckDetectableCallable>: call(this: Self, a: *mut NodeBase, b: *mut CheckDetectableCallable) -> bool = Self::call_check_detectable_callable);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckDynamicValue>: call(this: Self, a: *mut NodeBase, b: *mut CheckDynamicValue) -> bool = Self::call_check_dynamic_value);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckFloat64IsSmi>: call(this: Self, a: *mut NodeBase, b: *mut CheckFloat64IsSmi) -> bool = Self::call_check_float64_is_smi);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckFloat64SameValue>: call(this: Self, a: *mut NodeBase, b: *mut CheckFloat64SameValue) -> bool = Self::call_check_float64_same_value);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckHeapObject>: call(this: Self, a: *mut NodeBase, b: *mut CheckHeapObject) -> bool = Self::call_check_heap_object);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckHoleyFloat64IsSmi>: call(this: Self, a: *mut NodeBase, b: *mut CheckHoleyFloat64IsSmi) -> bool = Self::call_check_holey_float64_is_smi);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckHoleyFloat64NotHoleOrUndefined>: call(this: Self, a: *mut NodeBase, b: *mut CheckHoleyFloat64NotHoleOrUndefined) -> bool = Self::call_check_holey_float64_not_hole_or_undefined);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckHomomorphicMap>: call(this: Self, a: *mut NodeBase, b: *mut CheckHomomorphicMap) -> bool = Self::call_check_homomorphic_map);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckInstanceType>: call(this: Self, a: *mut NodeBase, b: *mut CheckInstanceType) -> bool = Self::call_check_instance_type);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckInt32Condition>: call(this: Self, a: *mut NodeBase, b: *mut CheckInt32Condition) -> bool = Self::call_check_int32_condition);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckInt32IsSmi>: call(this: Self, a: *mut NodeBase, b: *mut CheckInt32IsSmi) -> bool = Self::call_check_int32_is_smi);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckIntPtrIsSmi>: call(this: Self, a: *mut NodeBase, b: *mut CheckIntPtrIsSmi) -> bool = Self::call_check_int_ptr_is_smi);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckJSDataViewBounds>: call(this: Self, a: *mut NodeBase, b: *mut CheckJSDataViewBounds) -> bool = Self::call_check_js_data_view_bounds);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckJSReceiverOrNullOrUndefined>: call(this: Self, a: *mut NodeBase, b: *mut CheckJSReceiverOrNullOrUndefined) -> bool = Self::call_check_js_receiver_or_null_or_undefined);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckMaglevType>: call(this: Self, a: *mut NodeBase, b: *mut CheckMaglevType) -> bool = Self::call_check_maglev_type);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckMaps>: call(this: Self, a: *mut NodeBase, b: *mut CheckMaps) -> bool = Self::call_check_maps);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckMapsWithAlreadyLoadedMap>: call(this: Self, a: *mut NodeBase, b: *mut CheckMapsWithAlreadyLoadedMap) -> bool = Self::call_check_maps_with_already_loaded_map);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckMapsWithMigration>: call(this: Self, a: *mut NodeBase, b: *mut CheckMapsWithMigration) -> bool = Self::call_check_maps_with_migration);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckMapsWithMigrationAndDeopt>: call(this: Self, a: *mut NodeBase, b: *mut CheckMapsWithMigrationAndDeopt) -> bool = Self::call_check_maps_with_migration_and_deopt);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckNotHole>: call(this: Self, a: *mut NodeBase, b: *mut CheckNotHole) -> bool = Self::call_check_not_hole);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckNotUndefined>: call(this: Self, a: *mut NodeBase, b: *mut CheckNotUndefined) -> bool = Self::call_check_not_undefined);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckNumber>: call(this: Self, a: *mut NodeBase, b: *mut CheckNumber) -> bool = Self::call_check_number);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckSmi>: call(this: Self, a: *mut NodeBase, b: *mut CheckSmi) -> bool = Self::call_check_smi);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckString>: call(this: Self, a: *mut NodeBase, b: *mut CheckString) -> bool = Self::call_check_string);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckStringOrOddball>: call(this: Self, a: *mut NodeBase, b: *mut CheckStringOrOddball) -> bool = Self::call_check_string_or_oddball);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckStringOrStringWrapper>: call(this: Self, a: *mut NodeBase, b: *mut CheckStringOrStringWrapper) -> bool = Self::call_check_string_or_string_wrapper);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckSymbol>: call(this: Self, a: *mut NodeBase, b: *mut CheckSymbol) -> bool = Self::call_check_symbol);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckTypedArrayBounds>: call(this: Self, a: *mut NodeBase, b: *mut CheckTypedArrayBounds) -> bool = Self::call_check_typed_array_bounds);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckTypedArrayValid>: call(this: Self, a: *mut NodeBase, b: *mut CheckTypedArrayValid) -> bool = Self::call_check_typed_array_valid);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckUint32IsSmi>: call(this: Self, a: *mut NodeBase, b: *mut CheckUint32IsSmi) -> bool = Self::call_check_uint32_is_smi);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckValue>: call(this: Self, a: *mut NodeBase, b: *mut CheckValue) -> bool = Self::call_check_value);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckValueEqualsInt32>: call(this: Self, a: *mut NodeBase, b: *mut CheckValueEqualsInt32) -> bool = Self::call_check_value_equals_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckValueEqualsString>: call(this: Self, a: *mut NodeBase, b: *mut CheckValueEqualsString) -> bool = Self::call_check_value_equals_string);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedFloat64ToInt32>: call(this: Self, a: *mut NodeBase, b: *mut CheckedFloat64ToInt32) -> bool = Self::call_checked_float64_to_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedFloat64ToSmiSizedInt32>: call(this: Self, a: *mut NodeBase, b: *mut CheckedFloat64ToSmiSizedInt32) -> bool = Self::call_checked_float64_to_smi_sized_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedFloat64ToUint32>: call(this: Self, a: *mut NodeBase, b: *mut CheckedFloat64ToUint32) -> bool = Self::call_checked_float64_to_uint32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedHoleyFloat64ToFloat64>: call(this: Self, a: *mut NodeBase, b: *mut CheckedHoleyFloat64ToFloat64) -> bool = Self::call_checked_holey_float64_to_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedHoleyFloat64ToInt32>: call(this: Self, a: *mut NodeBase, b: *mut CheckedHoleyFloat64ToInt32) -> bool = Self::call_checked_holey_float64_to_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedHoleyFloat64ToSmiSizedInt32>: call(this: Self, a: *mut NodeBase, b: *mut CheckedHoleyFloat64ToSmiSizedInt32) -> bool = Self::call_checked_holey_float64_to_smi_sized_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedHoleyFloat64ToUint32>: call(this: Self, a: *mut NodeBase, b: *mut CheckedHoleyFloat64ToUint32) -> bool = Self::call_checked_holey_float64_to_uint32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedInt32ToUint32>: call(this: Self, a: *mut NodeBase, b: *mut CheckedInt32ToUint32) -> bool = Self::call_checked_int32_to_uint32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedIntPtrToInt32>: call(this: Self, a: *mut NodeBase, b: *mut CheckedIntPtrToInt32) -> bool = Self::call_checked_int_ptr_to_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedIntPtrToUint32>: call(this: Self, a: *mut NodeBase, b: *mut CheckedIntPtrToUint32) -> bool = Self::call_checked_int_ptr_to_uint32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedInternalizedString>: call(this: Self, a: *mut NodeBase, b: *mut CheckedInternalizedString) -> bool = Self::call_checked_internalized_string);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedNumberOrOddballToFloat64>: call(this: Self, a: *mut NodeBase, b: *mut CheckedNumberOrOddballToFloat64) -> bool = Self::call_checked_number_or_oddball_to_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedNumberOrOddballToHoleyFloat64>: call(this: Self, a: *mut NodeBase, b: *mut CheckedNumberOrOddballToHoleyFloat64) -> bool = Self::call_checked_number_or_oddball_to_holey_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedNumberOrOddballToUint8Clamped>: call(this: Self, a: *mut NodeBase, b: *mut CheckedNumberOrOddballToUint8Clamped) -> bool = Self::call_checked_number_or_oddball_to_uint8_clamped);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedNumberToFloat64>: call(this: Self, a: *mut NodeBase, b: *mut CheckedNumberToFloat64) -> bool = Self::call_checked_number_to_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedNumberToInt32>: call(this: Self, a: *mut NodeBase, b: *mut CheckedNumberToInt32) -> bool = Self::call_checked_number_to_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedObjectToIndex>: call(this: Self, a: *mut NodeBase, b: *mut CheckedObjectToIndex) -> bool = Self::call_checked_object_to_index);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedSmiDecrement>: call(this: Self, a: *mut NodeBase, b: *mut CheckedSmiDecrement) -> bool = Self::call_checked_smi_decrement);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedSmiIncrement>: call(this: Self, a: *mut NodeBase, b: *mut CheckedSmiIncrement) -> bool = Self::call_checked_smi_increment);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedSmiSizedInt32>: call(this: Self, a: *mut NodeBase, b: *mut CheckedSmiSizedInt32) -> bool = Self::call_checked_smi_sized_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedSmiTagFloat64>: call(this: Self, a: *mut NodeBase, b: *mut CheckedSmiTagFloat64) -> bool = Self::call_checked_smi_tag_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedSmiTagHoleyFloat64>: call(this: Self, a: *mut NodeBase, b: *mut CheckedSmiTagHoleyFloat64) -> bool = Self::call_checked_smi_tag_holey_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedSmiTagInt32>: call(this: Self, a: *mut NodeBase, b: *mut CheckedSmiTagInt32) -> bool = Self::call_checked_smi_tag_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedSmiTagIntPtr>: call(this: Self, a: *mut NodeBase, b: *mut CheckedSmiTagIntPtr) -> bool = Self::call_checked_smi_tag_int_ptr);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedSmiTagUint32>: call(this: Self, a: *mut NodeBase, b: *mut CheckedSmiTagUint32) -> bool = Self::call_checked_smi_tag_uint32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedSmiUntag>: call(this: Self, a: *mut NodeBase, b: *mut CheckedSmiUntag) -> bool = Self::call_checked_smi_untag);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckedUint32ToInt32>: call(this: Self, a: *mut NodeBase, b: *mut CheckedUint32ToInt32) -> bool = Self::call_checked_uint32_to_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CheckpointedJump>: call(this: Self, a: *mut NodeBase, b: *mut CheckpointedJump) -> bool = Self::call_checkpointed_jump);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ConsStringMap>: call(this: Self, a: *mut NodeBase, b: *mut ConsStringMap) -> bool = Self::call_cons_string_map);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ConstantGapMove>: call(this: Self, a: *mut NodeBase, b: *mut ConstantGapMove) -> bool = Self::call_constant_gap_move);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Construct>: call(this: Self, a: *mut NodeBase, b: *mut Construct) -> bool = Self::call_construct);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ConstructForwardVarargs>: call(this: Self, a: *mut NodeBase, b: *mut ConstructForwardVarargs) -> bool = Self::call_construct_forward_varargs);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ConstructWithSpread>: call(this: Self, a: *mut NodeBase, b: *mut ConstructWithSpread) -> bool = Self::call_construct_with_spread);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ConvertHoleToUndefined>: call(this: Self, a: *mut NodeBase, b: *mut ConvertHoleToUndefined) -> bool = Self::call_convert_hole_to_undefined);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ConvertReceiver>: call(this: Self, a: *mut NodeBase, b: *mut ConvertReceiver) -> bool = Self::call_convert_receiver);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CreateArrayLiteral>: call(this: Self, a: *mut NodeBase, b: *mut CreateArrayLiteral) -> bool = Self::call_create_array_literal);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CreateClosure>: call(this: Self, a: *mut NodeBase, b: *mut CreateClosure) -> bool = Self::call_create_closure);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CreateFastArrayElements>: call(this: Self, a: *mut NodeBase, b: *mut CreateFastArrayElements) -> bool = Self::call_create_fast_array_elements);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CreateFunctionContext>: call(this: Self, a: *mut NodeBase, b: *mut CreateFunctionContext) -> bool = Self::call_create_function_context);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CreateObjectLiteral>: call(this: Self, a: *mut NodeBase, b: *mut CreateObjectLiteral) -> bool = Self::call_create_object_literal);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CreateRegExpLiteral>: call(this: Self, a: *mut NodeBase, b: *mut CreateRegExpLiteral) -> bool = Self::call_create_regexp_literal);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CreateShallowArrayLiteral>: call(this: Self, a: *mut NodeBase, b: *mut CreateShallowArrayLiteral) -> bool = Self::call_create_shallow_array_literal);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut CreateShallowObjectLiteral>: call(this: Self, a: *mut NodeBase, b: *mut CreateShallowObjectLiteral) -> bool = Self::call_create_shallow_object_literal);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Dead>: call(this: Self, a: *mut NodeBase, b: *mut Dead) -> bool = Self::call_dead);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut DeadValue>: call(this: Self, a: *mut NodeBase, b: *mut DeadValue) -> bool = Self::call_dead_value);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut DebugBreak>: call(this: Self, a: *mut NodeBase, b: *mut DebugBreak) -> bool = Self::call_debug_break);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut DefineKeyedOwnGeneric>: call(this: Self, a: *mut NodeBase, b: *mut DefineKeyedOwnGeneric) -> bool = Self::call_define_keyed_own_generic);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut DefineNamedOwnGeneric>: call(this: Self, a: *mut NodeBase, b: *mut DefineNamedOwnGeneric) -> bool = Self::call_define_named_own_generic);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut DeleteProperty>: call(this: Self, a: *mut NodeBase, b: *mut DeleteProperty) -> bool = Self::call_delete_property);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Deopt>: call(this: Self, a: *mut NodeBase, b: *mut Deopt) -> bool = Self::call_deopt);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut EnsureWritableFastElements>: call(this: Self, a: *mut NodeBase, b: *mut EnsureWritableFastElements) -> bool = Self::call_ensure_writable_fast_elements);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ExtendPropertiesBackingStore>: call(this: Self, a: *mut NodeBase, b: *mut ExtendPropertiesBackingStore) -> bool = Self::call_extend_properties_backing_store);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut FastCreateClosure>: call(this: Self, a: *mut NodeBase, b: *mut FastCreateClosure) -> bool = Self::call_fast_create_closure);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64Abs>: call(this: Self, a: *mut NodeBase, b: *mut Float64Abs) -> bool = Self::call_float64_abs);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64Add>: call(this: Self, a: *mut NodeBase, b: *mut Float64Add) -> bool = Self::call_float64_add);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64Compare>: call(this: Self, a: *mut NodeBase, b: *mut Float64Compare) -> bool = Self::call_float64_compare);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64Constant>: call(this: Self, a: *mut NodeBase, b: *mut Float64Constant) -> bool = Self::call_float64_constant);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64CountLeadingZeros>: call(this: Self, a: *mut NodeBase, b: *mut Float64CountLeadingZeros) -> bool = Self::call_float64_count_leading_zeros);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64Divide>: call(this: Self, a: *mut NodeBase, b: *mut Float64Divide) -> bool = Self::call_float64_divide);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64Exponentiate>: call(this: Self, a: *mut NodeBase, b: *mut Float64Exponentiate) -> bool = Self::call_float64_exponentiate);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64Ieee754Binary>: call(this: Self, a: *mut NodeBase, b: *mut Float64Ieee754Binary) -> bool = Self::call_float64_ieee754_binary);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64Ieee754Unary>: call(this: Self, a: *mut NodeBase, b: *mut Float64Ieee754Unary) -> bool = Self::call_float64_ieee754_unary);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64Max>: call(this: Self, a: *mut NodeBase, b: *mut Float64Max) -> bool = Self::call_float64_max);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64Min>: call(this: Self, a: *mut NodeBase, b: *mut Float64Min) -> bool = Self::call_float64_min);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64Modulus>: call(this: Self, a: *mut NodeBase, b: *mut Float64Modulus) -> bool = Self::call_float64_modulus);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64Multiply>: call(this: Self, a: *mut NodeBase, b: *mut Float64Multiply) -> bool = Self::call_float64_multiply);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64Negate>: call(this: Self, a: *mut NodeBase, b: *mut Float64Negate) -> bool = Self::call_float64_negate);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64Round>: call(this: Self, a: *mut NodeBase, b: *mut Float64Round) -> bool = Self::call_float64_round);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64RoundToFloat32>: call(this: Self, a: *mut NodeBase, b: *mut Float64RoundToFloat32) -> bool = Self::call_float64_round_to_float32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64SameValue>: call(this: Self, a: *mut NodeBase, b: *mut Float64SameValue) -> bool = Self::call_float64_same_value);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64SpeculateSafeAdd>: call(this: Self, a: *mut NodeBase, b: *mut Float64SpeculateSafeAdd) -> bool = Self::call_float64_speculate_safe_add);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64Sqrt>: call(this: Self, a: *mut NodeBase, b: *mut Float64Sqrt) -> bool = Self::call_float64_sqrt);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64Subtract>: call(this: Self, a: *mut NodeBase, b: *mut Float64Subtract) -> bool = Self::call_float64_subtract);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64ToBoolean>: call(this: Self, a: *mut NodeBase, b: *mut Float64ToBoolean) -> bool = Self::call_float64_to_boolean);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64ToSilencedFloat64>: call(this: Self, a: *mut NodeBase, b: *mut Float64ToSilencedFloat64) -> bool = Self::call_float64_to_silenced_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64ToString>: call(this: Self, a: *mut NodeBase, b: *mut Float64ToString) -> bool = Self::call_float64_to_string);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64ToTagged>: call(this: Self, a: *mut NodeBase, b: *mut Float64ToTagged) -> bool = Self::call_float64_to_tagged);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Float64ToUint8Clamped>: call(this: Self, a: *mut NodeBase, b: *mut Float64ToUint8Clamped) -> bool = Self::call_float64_to_uint8_clamped);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ForInNext>: call(this: Self, a: *mut NodeBase, b: *mut ForInNext) -> bool = Self::call_for_in_next);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ForInPrepare>: call(this: Self, a: *mut NodeBase, b: *mut ForInPrepare) -> bool = Self::call_for_in_prepare);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut FulfillPromise>: call(this: Self, a: *mut NodeBase, b: *mut FulfillPromise) -> bool = Self::call_fulfill_promise);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut FunctionEntryStackCheck>: call(this: Self, a: *mut NodeBase, b: *mut FunctionEntryStackCheck) -> bool = Self::call_function_entry_stack_check);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GapMove>: call(this: Self, a: *mut NodeBase, b: *mut GapMove) -> bool = Self::call_gap_move);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GeneratorRestoreRegister>: call(this: Self, a: *mut NodeBase, b: *mut GeneratorRestoreRegister) -> bool = Self::call_generator_restore_register);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GeneratorStore>: call(this: Self, a: *mut NodeBase, b: *mut GeneratorStore) -> bool = Self::call_generator_store);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericAdd>: call(this: Self, a: *mut NodeBase, b: *mut GenericAdd) -> bool = Self::call_generic_add);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericBitwiseAnd>: call(this: Self, a: *mut NodeBase, b: *mut GenericBitwiseAnd) -> bool = Self::call_generic_bitwise_and);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericBitwiseNot>: call(this: Self, a: *mut NodeBase, b: *mut GenericBitwiseNot) -> bool = Self::call_generic_bitwise_not);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericBitwiseOr>: call(this: Self, a: *mut NodeBase, b: *mut GenericBitwiseOr) -> bool = Self::call_generic_bitwise_or);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericBitwiseXor>: call(this: Self, a: *mut NodeBase, b: *mut GenericBitwiseXor) -> bool = Self::call_generic_bitwise_xor);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericDecrement>: call(this: Self, a: *mut NodeBase, b: *mut GenericDecrement) -> bool = Self::call_generic_decrement);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericDivide>: call(this: Self, a: *mut NodeBase, b: *mut GenericDivide) -> bool = Self::call_generic_divide);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericEqual>: call(this: Self, a: *mut NodeBase, b: *mut GenericEqual) -> bool = Self::call_generic_equal);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericExponentiate>: call(this: Self, a: *mut NodeBase, b: *mut GenericExponentiate) -> bool = Self::call_generic_exponentiate);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericGreaterThan>: call(this: Self, a: *mut NodeBase, b: *mut GenericGreaterThan) -> bool = Self::call_generic_greater_than);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericGreaterThanOrEqual>: call(this: Self, a: *mut NodeBase, b: *mut GenericGreaterThanOrEqual) -> bool = Self::call_generic_greater_than_or_equal);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericIncrement>: call(this: Self, a: *mut NodeBase, b: *mut GenericIncrement) -> bool = Self::call_generic_increment);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericLessThan>: call(this: Self, a: *mut NodeBase, b: *mut GenericLessThan) -> bool = Self::call_generic_less_than);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericLessThanOrEqual>: call(this: Self, a: *mut NodeBase, b: *mut GenericLessThanOrEqual) -> bool = Self::call_generic_less_than_or_equal);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericModulus>: call(this: Self, a: *mut NodeBase, b: *mut GenericModulus) -> bool = Self::call_generic_modulus);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericMultiply>: call(this: Self, a: *mut NodeBase, b: *mut GenericMultiply) -> bool = Self::call_generic_multiply);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericNegate>: call(this: Self, a: *mut NodeBase, b: *mut GenericNegate) -> bool = Self::call_generic_negate);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericShiftLeft>: call(this: Self, a: *mut NodeBase, b: *mut GenericShiftLeft) -> bool = Self::call_generic_shift_left);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericShiftRight>: call(this: Self, a: *mut NodeBase, b: *mut GenericShiftRight) -> bool = Self::call_generic_shift_right);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericShiftRightLogical>: call(this: Self, a: *mut NodeBase, b: *mut GenericShiftRightLogical) -> bool = Self::call_generic_shift_right_logical);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericStrictEqual>: call(this: Self, a: *mut NodeBase, b: *mut GenericStrictEqual) -> bool = Self::call_generic_strict_equal);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GenericSubtract>: call(this: Self, a: *mut NodeBase, b: *mut GenericSubtract) -> bool = Self::call_generic_subtract);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GetContinuationPreservedEmbedderData>: call(this: Self, a: *mut NodeBase, b: *mut GetContinuationPreservedEmbedderData) -> bool = Self::call_get_continuation_preserved_embedder_data);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GetIterator>: call(this: Self, a: *mut NodeBase, b: *mut GetIterator) -> bool = Self::call_get_iterator);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GetKeyedGeneric>: call(this: Self, a: *mut NodeBase, b: *mut GetKeyedGeneric) -> bool = Self::call_get_keyed_generic);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GetSecondReturnedValue>: call(this: Self, a: *mut NodeBase, b: *mut GetSecondReturnedValue) -> bool = Self::call_get_second_returned_value);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut GetTemplateObject>: call(this: Self, a: *mut NodeBase, b: *mut GetTemplateObject) -> bool = Self::call_get_template_object);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut HandleNoHeapWritesInterrupt>: call(this: Self, a: *mut NodeBase, b: *mut HandleNoHeapWritesInterrupt) -> bool = Self::call_handle_no_heap_writes_interrupt);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut HasInPrototypeChain>: call(this: Self, a: *mut NodeBase, b: *mut HasInPrototypeChain) -> bool = Self::call_has_in_prototype_chain);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut HeapConstant>: call(this: Self, a: *mut NodeBase, b: *mut HeapConstant) -> bool = Self::call_heap_constant);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut HoleyFloat64Constant>: call(this: Self, a: *mut NodeBase, b: *mut HoleyFloat64Constant) -> bool = Self::call_holey_float64_constant);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut HoleyFloat64IsUndefinedOrHole>: call(this: Self, a: *mut NodeBase, b: *mut HoleyFloat64IsUndefinedOrHole) -> bool = Self::call_holey_float64_is_undefined_or_hole);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut HoleyFloat64ToTagged>: call(this: Self, a: *mut NodeBase, b: *mut HoleyFloat64ToTagged) -> bool = Self::call_holey_float64_to_tagged);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Identity>: call(this: Self, a: *mut NodeBase, b: *mut Identity) -> bool = Self::call_identity);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut InitialValue>: call(this: Self, a: *mut NodeBase, b: *mut InitialValue) -> bool = Self::call_initial_value);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut InlinedAllocation>: call(this: Self, a: *mut NodeBase, b: *mut InlinedAllocation) -> bool = Self::call_inlined_allocation);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32AbsWithOverflow>: call(this: Self, a: *mut NodeBase, b: *mut Int32AbsWithOverflow) -> bool = Self::call_int32_abs_with_overflow);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32Add>: call(this: Self, a: *mut NodeBase, b: *mut Int32Add) -> bool = Self::call_int32_add);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32AddWithOverflow>: call(this: Self, a: *mut NodeBase, b: *mut Int32AddWithOverflow) -> bool = Self::call_int32_add_with_overflow);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32BitwiseAnd>: call(this: Self, a: *mut NodeBase, b: *mut Int32BitwiseAnd) -> bool = Self::call_int32_bitwise_and);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32BitwiseNot>: call(this: Self, a: *mut NodeBase, b: *mut Int32BitwiseNot) -> bool = Self::call_int32_bitwise_not);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32BitwiseOr>: call(this: Self, a: *mut NodeBase, b: *mut Int32BitwiseOr) -> bool = Self::call_int32_bitwise_or);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32BitwiseXor>: call(this: Self, a: *mut NodeBase, b: *mut Int32BitwiseXor) -> bool = Self::call_int32_bitwise_xor);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32Compare>: call(this: Self, a: *mut NodeBase, b: *mut Int32Compare) -> bool = Self::call_int32_compare);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32Constant>: call(this: Self, a: *mut NodeBase, b: *mut Int32Constant) -> bool = Self::call_int32_constant);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32CountLeadingZeros>: call(this: Self, a: *mut NodeBase, b: *mut Int32CountLeadingZeros) -> bool = Self::call_int32_count_leading_zeros);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32Decrement>: call(this: Self, a: *mut NodeBase, b: *mut Int32Decrement) -> bool = Self::call_int32_decrement);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32DecrementWithOverflow>: call(this: Self, a: *mut NodeBase, b: *mut Int32DecrementWithOverflow) -> bool = Self::call_int32_decrement_with_overflow);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32Divide>: call(this: Self, a: *mut NodeBase, b: *mut Int32Divide) -> bool = Self::call_int32_divide);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32DivideWithOverflow>: call(this: Self, a: *mut NodeBase, b: *mut Int32DivideWithOverflow) -> bool = Self::call_int32_divide_with_overflow);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32Increment>: call(this: Self, a: *mut NodeBase, b: *mut Int32Increment) -> bool = Self::call_int32_increment);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32IncrementWithOverflow>: call(this: Self, a: *mut NodeBase, b: *mut Int32IncrementWithOverflow) -> bool = Self::call_int32_increment_with_overflow);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32ModulusWithOverflow>: call(this: Self, a: *mut NodeBase, b: *mut Int32ModulusWithOverflow) -> bool = Self::call_int32_modulus_with_overflow);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32Multiply>: call(this: Self, a: *mut NodeBase, b: *mut Int32Multiply) -> bool = Self::call_int32_multiply);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32MultiplyOverflownBits>: call(this: Self, a: *mut NodeBase, b: *mut Int32MultiplyOverflownBits) -> bool = Self::call_int32_multiply_overflown_bits);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32MultiplyWithOverflow>: call(this: Self, a: *mut NodeBase, b: *mut Int32MultiplyWithOverflow) -> bool = Self::call_int32_multiply_with_overflow);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32NegateWithOverflow>: call(this: Self, a: *mut NodeBase, b: *mut Int32NegateWithOverflow) -> bool = Self::call_int32_negate_with_overflow);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32ShiftLeft>: call(this: Self, a: *mut NodeBase, b: *mut Int32ShiftLeft) -> bool = Self::call_int32_shift_left);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32ShiftRight>: call(this: Self, a: *mut NodeBase, b: *mut Int32ShiftRight) -> bool = Self::call_int32_shift_right);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32ShiftRightLogical>: call(this: Self, a: *mut NodeBase, b: *mut Int32ShiftRightLogical) -> bool = Self::call_int32_shift_right_logical);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32Subtract>: call(this: Self, a: *mut NodeBase, b: *mut Int32Subtract) -> bool = Self::call_int32_subtract);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32SubtractWithOverflow>: call(this: Self, a: *mut NodeBase, b: *mut Int32SubtractWithOverflow) -> bool = Self::call_int32_subtract_with_overflow);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32ToBoolean>: call(this: Self, a: *mut NodeBase, b: *mut Int32ToBoolean) -> bool = Self::call_int32_to_boolean);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32ToNumber>: call(this: Self, a: *mut NodeBase, b: *mut Int32ToNumber) -> bool = Self::call_int32_to_number);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32ToString>: call(this: Self, a: *mut NodeBase, b: *mut Int32ToString) -> bool = Self::call_int32_to_string);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Int32ToUint8Clamped>: call(this: Self, a: *mut NodeBase, b: *mut Int32ToUint8Clamped) -> bool = Self::call_int32_to_uint8_clamped);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut IntPtrConstant>: call(this: Self, a: *mut NodeBase, b: *mut IntPtrConstant) -> bool = Self::call_int_ptr_constant);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut IntPtrToBoolean>: call(this: Self, a: *mut NodeBase, b: *mut IntPtrToBoolean) -> bool = Self::call_int_ptr_to_boolean);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut IntPtrToNumber>: call(this: Self, a: *mut NodeBase, b: *mut IntPtrToNumber) -> bool = Self::call_int_ptr_to_number);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Jump>: call(this: Self, a: *mut NodeBase, b: *mut Jump) -> bool = Self::call_jump);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut JumpLoop>: call(this: Self, a: *mut NodeBase, b: *mut JumpLoop) -> bool = Self::call_jump_loop);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadContextSlot>: call(this: Self, a: *mut NodeBase, b: *mut LoadContextSlot) -> bool = Self::call_load_context_slot);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadContextSlotNoCells>: call(this: Self, a: *mut NodeBase, b: *mut LoadContextSlotNoCells) -> bool = Self::call_load_context_slot_no_cells);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadDataViewByteLength>: call(this: Self, a: *mut NodeBase, b: *mut LoadDataViewByteLength) -> bool = Self::call_load_data_view_byte_length);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadDataViewDataPointer>: call(this: Self, a: *mut NodeBase, b: *mut LoadDataViewDataPointer) -> bool = Self::call_load_data_view_data_pointer);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadDictionaryField>: call(this: Self, a: *mut NodeBase, b: *mut LoadDictionaryField) -> bool = Self::call_load_dictionary_field);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadDoubleConstantTypedArrayElement>: call(this: Self, a: *mut NodeBase, b: *mut LoadDoubleConstantTypedArrayElement) -> bool = Self::call_load_double_constant_typed_array_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadDoubleDataViewElement>: call(this: Self, a: *mut NodeBase, b: *mut LoadDoubleDataViewElement) -> bool = Self::call_load_double_data_view_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadDoubleTypedArrayElement>: call(this: Self, a: *mut NodeBase, b: *mut LoadDoubleTypedArrayElement) -> bool = Self::call_load_double_typed_array_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadEnumCacheLength>: call(this: Self, a: *mut NodeBase, b: *mut LoadEnumCacheLength) -> bool = Self::call_load_enum_cache_length);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadFixedArrayElement>: call(this: Self, a: *mut NodeBase, b: *mut LoadFixedArrayElement) -> bool = Self::call_load_fixed_array_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadFixedDoubleArrayElement>: call(this: Self, a: *mut NodeBase, b: *mut LoadFixedDoubleArrayElement) -> bool = Self::call_load_fixed_double_array_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadFloat64>: call(this: Self, a: *mut NodeBase, b: *mut LoadFloat64) -> bool = Self::call_load_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadGlobal>: call(this: Self, a: *mut NodeBase, b: *mut LoadGlobal) -> bool = Self::call_load_global);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadHoleyFixedDoubleArrayElement>: call(this: Self, a: *mut NodeBase, b: *mut LoadHoleyFixedDoubleArrayElement) -> bool = Self::call_load_holey_fixed_double_array_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadInt32>: call(this: Self, a: *mut NodeBase, b: *mut LoadInt32) -> bool = Self::call_load_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadInt32DataViewElement>: call(this: Self, a: *mut NodeBase, b: *mut LoadInt32DataViewElement) -> bool = Self::call_load_int32_data_view_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadNamedFromSuperGeneric>: call(this: Self, a: *mut NodeBase, b: *mut LoadNamedFromSuperGeneric) -> bool = Self::call_load_named_from_super_generic);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadNamedGeneric>: call(this: Self, a: *mut NodeBase, b: *mut LoadNamedGeneric) -> bool = Self::call_load_named_generic);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadSignedIntConstantTypedArrayElement>: call(this: Self, a: *mut NodeBase, b: *mut LoadSignedIntConstantTypedArrayElement) -> bool = Self::call_load_signed_int_constant_typed_array_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadSignedIntTypedArrayElement>: call(this: Self, a: *mut NodeBase, b: *mut LoadSignedIntTypedArrayElement) -> bool = Self::call_load_signed_int_typed_array_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadTaggedField>: call(this: Self, a: *mut NodeBase, b: *mut LoadTaggedField) -> bool = Self::call_load_tagged_field);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadTaggedFieldByFieldIndex>: call(this: Self, a: *mut NodeBase, b: *mut LoadTaggedFieldByFieldIndex) -> bool = Self::call_load_tagged_field_by_field_index);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadTypedArrayLength>: call(this: Self, a: *mut NodeBase, b: *mut LoadTypedArrayLength) -> bool = Self::call_load_typed_array_length);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadUint32DataViewElement>: call(this: Self, a: *mut NodeBase, b: *mut LoadUint32DataViewElement) -> bool = Self::call_load_uint32_data_view_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadUnsignedIntConstantTypedArrayElement>: call(this: Self, a: *mut NodeBase, b: *mut LoadUnsignedIntConstantTypedArrayElement) -> bool = Self::call_load_unsigned_int_constant_typed_array_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LoadUnsignedIntTypedArrayElement>: call(this: Self, a: *mut NodeBase, b: *mut LoadUnsignedIntTypedArrayElement) -> bool = Self::call_load_unsigned_int_typed_array_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut LogicalNot>: call(this: Self, a: *mut NodeBase, b: *mut LogicalNot) -> bool = Self::call_logical_not);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut MajorGCForCompilerTesting>: call(this: Self, a: *mut NodeBase, b: *mut MajorGCForCompilerTesting) -> bool = Self::call_major_gc_for_compiler_testing);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut MapPrototypeGet>: call(this: Self, a: *mut NodeBase, b: *mut MapPrototypeGet) -> bool = Self::call_map_prototype_get);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut MapPrototypeGetInt32Key>: call(this: Self, a: *mut NodeBase, b: *mut MapPrototypeGetInt32Key) -> bool = Self::call_map_prototype_get_int32_key);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut MaybeGrowFastElements>: call(this: Self, a: *mut NodeBase, b: *mut MaybeGrowFastElements) -> bool = Self::call_maybe_grow_fast_elements);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut MigrateMapIfNeeded>: call(this: Self, a: *mut NodeBase, b: *mut MigrateMapIfNeeded) -> bool = Self::call_migrate_map_if_needed);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut NewConsString>: call(this: Self, a: *mut NodeBase, b: *mut NewConsString) -> bool = Self::call_new_cons_string);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut NumberToString>: call(this: Self, a: *mut NodeBase, b: *mut NumberToString) -> bool = Self::call_number_to_string);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ObjectIsArray>: call(this: Self, a: *mut NodeBase, b: *mut ObjectIsArray) -> bool = Self::call_object_is_array);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Phi>: call(this: Self, a: *mut NodeBase, b: *mut Phi) -> bool = Self::call_phi);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ProcessWasmArgument>: call(this: Self, a: *mut NodeBase, b: *mut ProcessWasmArgument) -> bool = Self::call_process_wasm_argument);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ReduceInterruptBudgetForLoop>: call(this: Self, a: *mut NodeBase, b: *mut ReduceInterruptBudgetForLoop) -> bool = Self::call_reduce_interrupt_budget_for_loop);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ReduceInterruptBudgetForReturn>: call(this: Self, a: *mut NodeBase, b: *mut ReduceInterruptBudgetForReturn) -> bool = Self::call_reduce_interrupt_budget_for_return);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut RegisterInput>: call(this: Self, a: *mut NodeBase, b: *mut RegisterInput) -> bool = Self::call_register_input);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut RestLength>: call(this: Self, a: *mut NodeBase, b: *mut RestLength) -> bool = Self::call_rest_length);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Retain>: call(this: Self, a: *mut NodeBase, b: *mut Retain) -> bool = Self::call_retain);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Return>: call(this: Self, a: *mut NodeBase, b: *mut Return) -> bool = Self::call_return);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ReturnedValue>: call(this: Self, a: *mut NodeBase, b: *mut ReturnedValue) -> bool = Self::call_returned_value);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut RootConstant>: call(this: Self, a: *mut NodeBase, b: *mut RootConstant) -> bool = Self::call_root_constant);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut SetContinuationPreservedEmbedderData>: call(this: Self, a: *mut NodeBase, b: *mut SetContinuationPreservedEmbedderData) -> bool = Self::call_set_continuation_preserved_embedder_data);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut SetKeyedGeneric>: call(this: Self, a: *mut NodeBase, b: *mut SetKeyedGeneric) -> bool = Self::call_set_keyed_generic);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut SetNamedGeneric>: call(this: Self, a: *mut NodeBase, b: *mut SetNamedGeneric) -> bool = Self::call_set_named_generic);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut SetPendingMessage>: call(this: Self, a: *mut NodeBase, b: *mut SetPendingMessage) -> bool = Self::call_set_pending_message);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut SetPrototypeHas>: call(this: Self, a: *mut NodeBase, b: *mut SetPrototypeHas) -> bool = Self::call_set_prototype_has);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut SmiConstant>: call(this: Self, a: *mut NodeBase, b: *mut SmiConstant) -> bool = Self::call_smi_constant);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut SmiToString>: call(this: Self, a: *mut NodeBase, b: *mut SmiToString) -> bool = Self::call_smi_to_string);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreContextSlotWithWriteBarrier>: call(this: Self, a: *mut NodeBase, b: *mut StoreContextSlotWithWriteBarrier) -> bool = Self::call_store_context_slot_with_write_barrier);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreDoubleConstantTypedArrayElement>: call(this: Self, a: *mut NodeBase, b: *mut StoreDoubleConstantTypedArrayElement) -> bool = Self::call_store_double_constant_typed_array_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreDoubleDataViewElement>: call(this: Self, a: *mut NodeBase, b: *mut StoreDoubleDataViewElement) -> bool = Self::call_store_double_data_view_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreDoubleTypedArrayElement>: call(this: Self, a: *mut NodeBase, b: *mut StoreDoubleTypedArrayElement) -> bool = Self::call_store_double_typed_array_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreFixedArrayElementNoWriteBarrier>: call(this: Self, a: *mut NodeBase, b: *mut StoreFixedArrayElementNoWriteBarrier) -> bool = Self::call_store_fixed_array_element_no_write_barrier);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreFixedArrayElementWithWriteBarrier>: call(this: Self, a: *mut NodeBase, b: *mut StoreFixedArrayElementWithWriteBarrier) -> bool = Self::call_store_fixed_array_element_with_write_barrier);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreFixedDoubleArrayElement>: call(this: Self, a: *mut NodeBase, b: *mut StoreFixedDoubleArrayElement) -> bool = Self::call_store_fixed_double_array_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreFixedDoubleArrayHole>: call(this: Self, a: *mut NodeBase, b: *mut StoreFixedDoubleArrayHole) -> bool = Self::call_store_fixed_double_array_hole);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreFixedHoleyDoubleArrayElement>: call(this: Self, a: *mut NodeBase, b: *mut StoreFixedHoleyDoubleArrayElement) -> bool = Self::call_store_fixed_holey_double_array_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreFloat64>: call(this: Self, a: *mut NodeBase, b: *mut StoreFloat64) -> bool = Self::call_store_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreFloat64ContextCell>: call(this: Self, a: *mut NodeBase, b: *mut StoreFloat64ContextCell) -> bool = Self::call_store_float64_context_cell);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreGlobal>: call(this: Self, a: *mut NodeBase, b: *mut StoreGlobal) -> bool = Self::call_store_global);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreInArrayLiteralGeneric>: call(this: Self, a: *mut NodeBase, b: *mut StoreInArrayLiteralGeneric) -> bool = Self::call_store_in_array_literal_generic);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreInt32>: call(this: Self, a: *mut NodeBase, b: *mut StoreInt32) -> bool = Self::call_store_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreInt32ContextCell>: call(this: Self, a: *mut NodeBase, b: *mut StoreInt32ContextCell) -> bool = Self::call_store_int32_context_cell);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreInt32DataViewElement>: call(this: Self, a: *mut NodeBase, b: *mut StoreInt32DataViewElement) -> bool = Self::call_store_int32_data_view_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreIntConstantTypedArrayElement>: call(this: Self, a: *mut NodeBase, b: *mut StoreIntConstantTypedArrayElement) -> bool = Self::call_store_int_constant_typed_array_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreIntTypedArrayElement>: call(this: Self, a: *mut NodeBase, b: *mut StoreIntTypedArrayElement) -> bool = Self::call_store_int_typed_array_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreMap>: call(this: Self, a: *mut NodeBase, b: *mut StoreMap) -> bool = Self::call_store_map);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreSmiContextCell>: call(this: Self, a: *mut NodeBase, b: *mut StoreSmiContextCell) -> bool = Self::call_store_smi_context_cell);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreTaggedFieldNoWriteBarrier>: call(this: Self, a: *mut NodeBase, b: *mut StoreTaggedFieldNoWriteBarrier) -> bool = Self::call_store_tagged_field_no_write_barrier);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreTaggedFieldWithWriteBarrier>: call(this: Self, a: *mut NodeBase, b: *mut StoreTaggedFieldWithWriteBarrier) -> bool = Self::call_store_tagged_field_with_write_barrier);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StoreTrustedPointerFieldWithWriteBarrier>: call(this: Self, a: *mut NodeBase, b: *mut StoreTrustedPointerFieldWithWriteBarrier) -> bool = Self::call_store_trusted_pointer_field_with_write_barrier);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StringAt>: call(this: Self, a: *mut NodeBase, b: *mut StringAt) -> bool = Self::call_string_at);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StringConcat>: call(this: Self, a: *mut NodeBase, b: *mut StringConcat) -> bool = Self::call_string_concat);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StringEqual>: call(this: Self, a: *mut NodeBase, b: *mut StringEqual) -> bool = Self::call_string_equal);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StringIndexOf>: call(this: Self, a: *mut NodeBase, b: *mut StringIndexOf) -> bool = Self::call_string_index_of);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StringLength>: call(this: Self, a: *mut NodeBase, b: *mut StringLength) -> bool = Self::call_string_length);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StringLocaleCompareIntl>: call(this: Self, a: *mut NodeBase, b: *mut StringLocaleCompareIntl) -> bool = Self::call_string_locale_compare_intl);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StringSlice>: call(this: Self, a: *mut NodeBase, b: *mut StringSlice) -> bool = Self::call_string_slice);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut StringSubstring>: call(this: Self, a: *mut NodeBase, b: *mut StringSubstring) -> bool = Self::call_string_substring);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Switch>: call(this: Self, a: *mut NodeBase, b: *mut Switch) -> bool = Self::call_switch);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TaggedCountLeadingZeros>: call(this: Self, a: *mut NodeBase, b: *mut TaggedCountLeadingZeros) -> bool = Self::call_tagged_count_leading_zeros);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TaggedEqual>: call(this: Self, a: *mut NodeBase, b: *mut TaggedEqual) -> bool = Self::call_tagged_equal);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TaggedIndexConstant>: call(this: Self, a: *mut NodeBase, b: *mut TaggedIndexConstant) -> bool = Self::call_tagged_index_constant);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TaggedNotEqual>: call(this: Self, a: *mut NodeBase, b: *mut TaggedNotEqual) -> bool = Self::call_tagged_not_equal);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TestInstanceOf>: call(this: Self, a: *mut NodeBase, b: *mut TestInstanceOf) -> bool = Self::call_test_instance_of);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TestTypeOf>: call(this: Self, a: *mut NodeBase, b: *mut TestTypeOf) -> bool = Self::call_test_type_of);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TestUndetectable>: call(this: Self, a: *mut NodeBase, b: *mut TestUndetectable) -> bool = Self::call_test_undetectable);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Throw>: call(this: Self, a: *mut NodeBase, b: *mut Throw) -> bool = Self::call_throw);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ThrowIfNotCallable>: call(this: Self, a: *mut NodeBase, b: *mut ThrowIfNotCallable) -> bool = Self::call_throw_if_not_callable);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ThrowIfNotSuperConstructor>: call(this: Self, a: *mut NodeBase, b: *mut ThrowIfNotSuperConstructor) -> bool = Self::call_throw_if_not_super_constructor);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ThrowReferenceErrorIfTdzHole>: call(this: Self, a: *mut NodeBase, b: *mut ThrowReferenceErrorIfTdzHole) -> bool = Self::call_throw_reference_error_if_tdz_hole);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ThrowSuperAlreadyCalledIfNotTdzHole>: call(this: Self, a: *mut NodeBase, b: *mut ThrowSuperAlreadyCalledIfNotTdzHole) -> bool = Self::call_throw_super_already_called_if_not_tdz_hole);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ThrowSuperNotCalledIfTdzHole>: call(this: Self, a: *mut NodeBase, b: *mut ThrowSuperNotCalledIfTdzHole) -> bool = Self::call_throw_super_not_called_if_tdz_hole);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ToBoolean>: call(this: Self, a: *mut NodeBase, b: *mut ToBoolean) -> bool = Self::call_to_boolean);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ToBooleanLogicalNot>: call(this: Self, a: *mut NodeBase, b: *mut ToBooleanLogicalNot) -> bool = Self::call_to_boolean_logical_not);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ToName>: call(this: Self, a: *mut NodeBase, b: *mut ToName) -> bool = Self::call_to_name);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ToNumberOrNumeric>: call(this: Self, a: *mut NodeBase, b: *mut ToNumberOrNumeric) -> bool = Self::call_to_number_or_numeric);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ToObject>: call(this: Self, a: *mut NodeBase, b: *mut ToObject) -> bool = Self::call_to_object);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut ToString>: call(this: Self, a: *mut NodeBase, b: *mut ToString) -> bool = Self::call_to_string);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TransitionAndStoreArrayElement>: call(this: Self, a: *mut NodeBase, b: *mut TransitionAndStoreArrayElement) -> bool = Self::call_transition_and_store_array_element);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TransitionElementsKind>: call(this: Self, a: *mut NodeBase, b: *mut TransitionElementsKind) -> bool = Self::call_transition_elements_kind);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TransitionElementsKindOrCheckMap>: call(this: Self, a: *mut NodeBase, b: *mut TransitionElementsKindOrCheckMap) -> bool = Self::call_transition_elements_kind_or_check_map);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Trap>: call(this: Self, a: *mut NodeBase, b: *mut Trap) -> bool = Self::call_trap);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TruncateCheckedNumberAsSafeIntToInt32>: call(this: Self, a: *mut NodeBase, b: *mut TruncateCheckedNumberAsSafeIntToInt32) -> bool = Self::call_truncate_checked_number_as_safe_int_to_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TruncateCheckedNumberOrOddballToInt32>: call(this: Self, a: *mut NodeBase, b: *mut TruncateCheckedNumberOrOddballToInt32) -> bool = Self::call_truncate_checked_number_or_oddball_to_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TruncateFloat64AsSafeIntToInt32>: call(this: Self, a: *mut NodeBase, b: *mut TruncateFloat64AsSafeIntToInt32) -> bool = Self::call_truncate_float64_as_safe_int_to_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TruncateFloat64ToInt32>: call(this: Self, a: *mut NodeBase, b: *mut TruncateFloat64ToInt32) -> bool = Self::call_truncate_float64_to_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TruncateHoleyFloat64AsSafeIntToInt32>: call(this: Self, a: *mut NodeBase, b: *mut TruncateHoleyFloat64AsSafeIntToInt32) -> bool = Self::call_truncate_holey_float64_as_safe_int_to_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TruncateHoleyFloat64ToInt32>: call(this: Self, a: *mut NodeBase, b: *mut TruncateHoleyFloat64ToInt32) -> bool = Self::call_truncate_holey_float64_to_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TruncateUint32ToInt32>: call(this: Self, a: *mut NodeBase, b: *mut TruncateUint32ToInt32) -> bool = Self::call_truncate_uint32_to_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TruncateUnsafeNumberAsSafeIntToInt32>: call(this: Self, a: *mut NodeBase, b: *mut TruncateUnsafeNumberAsSafeIntToInt32) -> bool = Self::call_truncate_unsafe_number_as_safe_int_to_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TruncateUnsafeNumberOrOddballToInt32>: call(this: Self, a: *mut NodeBase, b: *mut TruncateUnsafeNumberOrOddballToInt32) -> bool = Self::call_truncate_unsafe_number_or_oddball_to_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TrustedConstant>: call(this: Self, a: *mut NodeBase, b: *mut TrustedConstant) -> bool = Self::call_trusted_constant);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut TurbofanStaticAssert>: call(this: Self, a: *mut NodeBase, b: *mut TurbofanStaticAssert) -> bool = Self::call_turbofan_static_assert);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Uint32Constant>: call(this: Self, a: *mut NodeBase, b: *mut Uint32Constant) -> bool = Self::call_uint32_constant);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Uint32ToNumber>: call(this: Self, a: *mut NodeBase, b: *mut Uint32ToNumber) -> bool = Self::call_uint32_to_number);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut Uint32ToUint8Clamped>: call(this: Self, a: *mut NodeBase, b: *mut Uint32ToUint8Clamped) -> bool = Self::call_uint32_to_uint8_clamped);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut UnsafeFloat64ToHoleyFloat64>: call(this: Self, a: *mut NodeBase, b: *mut UnsafeFloat64ToHoleyFloat64) -> bool = Self::call_unsafe_float64_to_holey_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut UnsafeFloat64ToInt32>: call(this: Self, a: *mut NodeBase, b: *mut UnsafeFloat64ToInt32) -> bool = Self::call_unsafe_float64_to_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut UnsafeHoleyFloat64ToFloat64>: call(this: Self, a: *mut NodeBase, b: *mut UnsafeHoleyFloat64ToFloat64) -> bool = Self::call_unsafe_holey_float64_to_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut UnsafeHoleyFloat64ToInt32>: call(this: Self, a: *mut NodeBase, b: *mut UnsafeHoleyFloat64ToInt32) -> bool = Self::call_unsafe_holey_float64_to_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut UnsafeInt32ToUint32>: call(this: Self, a: *mut NodeBase, b: *mut UnsafeInt32ToUint32) -> bool = Self::call_unsafe_int32_to_uint32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut UnsafeNumberOrOddballToFloat64>: call(this: Self, a: *mut NodeBase, b: *mut UnsafeNumberOrOddballToFloat64) -> bool = Self::call_unsafe_number_or_oddball_to_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut UnsafeNumberOrOddballToHoleyFloat64>: call(this: Self, a: *mut NodeBase, b: *mut UnsafeNumberOrOddballToHoleyFloat64) -> bool = Self::call_unsafe_number_or_oddball_to_holey_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut UnsafeNumberToFloat64>: call(this: Self, a: *mut NodeBase, b: *mut UnsafeNumberToFloat64) -> bool = Self::call_unsafe_number_to_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut UnsafeSmiTagFloat64>: call(this: Self, a: *mut NodeBase, b: *mut UnsafeSmiTagFloat64) -> bool = Self::call_unsafe_smi_tag_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut UnsafeSmiTagHoleyFloat64>: call(this: Self, a: *mut NodeBase, b: *mut UnsafeSmiTagHoleyFloat64) -> bool = Self::call_unsafe_smi_tag_holey_float64);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut UnsafeSmiTagInt32>: call(this: Self, a: *mut NodeBase, b: *mut UnsafeSmiTagInt32) -> bool = Self::call_unsafe_smi_tag_int32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut UnsafeSmiTagIntPtr>: call(this: Self, a: *mut NodeBase, b: *mut UnsafeSmiTagIntPtr) -> bool = Self::call_unsafe_smi_tag_int_ptr);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut UnsafeSmiTagUint32>: call(this: Self, a: *mut NodeBase, b: *mut UnsafeSmiTagUint32) -> bool = Self::call_unsafe_smi_tag_uint32);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut UnsafeSmiUntag>: call(this: Self, a: *mut NodeBase, b: *mut UnsafeSmiUntag) -> bool = Self::call_unsafe_smi_untag);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut UnwrapStringWrapper>: call(this: Self, a: *mut NodeBase, b: *mut UnwrapStringWrapper) -> bool = Self::call_unwrap_string_wrapper);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut UpdateJSArrayLength>: call(this: Self, a: *mut NodeBase, b: *mut UpdateJSArrayLength) -> bool = Self::call_update_js_array_length);
rt::forward!(HashEqEq<*mut NodeBase> as CallWithValue<*mut NodeBase, *mut WeakMapPrototypeGet>: call(this: Self, a: *mut NodeBase, b: *mut WeakMapPrototypeGet) -> bool = Self::call_weak_map_prototype_get);
