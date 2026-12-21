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
use crate::lib::string_view::{eq, string_view};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::operations::AllocateOp;
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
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
use rt::{Place as _, Ptr, Text as _};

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

impl<T: Copy> HashEqHash<Ptr<T>> {
    #[inline]
    pub unsafe fn hash_with_seed(self, ptr: Ptr<T>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<T>> { _empty: 0, _of: PhantomData }, ptr, seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_ptr<U: Copy>(self, ptr: Ptr<U>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<_, Ptr<T>>(Hash::<Ptr<T>> { _empty: 0, _of: PhantomData }, ptr.cast(), seed)
    }
}

impl HashEqHash<Ptr<Isolate>> {
    #[inline]
    pub unsafe fn hash_with_seed_ptrrtcvoid(self, ptr: Ptr<Ptr<rt::c_void>>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash::<_, Ptr<Isolate>>(
            Hash::<Ptr<Isolate>> { _empty: 0, _of: PhantomData },
            Ptr::null(),
            seed,
        )
    }
}

impl HashEqHash<Ptr<NodeBase>> {
    #[inline]
    pub unsafe fn hash_with_seed_abort(self, ptr: Ptr<Abort>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_allocate_elements_array(self, ptr: Ptr<AllocateElementsArray>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_allocation_block(self, ptr: Ptr<AllocationBlock>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_arguments_elements(self, ptr: Ptr<ArgumentsElements>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_arguments_length(self, ptr: Ptr<ArgumentsLength>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_assert_escape_analysis_elided(
        self,
        ptr: Ptr<AssertEscapeAnalysisElided>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_assert_int32(self, ptr: Ptr<AssertInt32>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_assert_peeled(self, ptr: Ptr<AssertPeeled>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_assert_range_float64(self, ptr: Ptr<AssertRangeFloat64>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_assert_range_int32(self, ptr: Ptr<AssertRangeInt32>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_assume_map(self, ptr: Ptr<AssumeMap>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_assume_type(self, ptr: Ptr<AssumeType>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_bigint_binary_operation(self, ptr: Ptr<BigIntBinaryOperation>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_bigint_compare(self, ptr: Ptr<BigIntCompare>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_bigint_negate(self, ptr: Ptr<BigIntNegate>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_float64_compare(
        self,
        ptr: Ptr<BranchIfFloat64Compare>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_float64_is_hole(
        self,
        ptr: Ptr<BranchIfFloat64IsHole>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_float64_is_undefined_or_hole(
        self,
        ptr: Ptr<BranchIfFloat64IsUndefinedOrHole>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_float64_to_boolean_true(
        self,
        ptr: Ptr<BranchIfFloat64ToBooleanTrue>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_holey_float64_to_boolean_true(
        self,
        ptr: Ptr<BranchIfHoleyFloat64ToBooleanTrue>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_int32_bitwise_and_non_zero(
        self,
        ptr: Ptr<BranchIfInt32BitwiseAndNonZero>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_int32_compare(self, ptr: Ptr<BranchIfInt32Compare>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_int32_to_boolean_true(
        self,
        ptr: Ptr<BranchIfInt32ToBooleanTrue>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_int_ptr_to_boolean_true(
        self,
        ptr: Ptr<BranchIfIntPtrToBooleanTrue>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_js_receiver(self, ptr: Ptr<BranchIfJSReceiver>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_reference_equal(
        self,
        ptr: Ptr<BranchIfReferenceEqual>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_root_constant(self, ptr: Ptr<BranchIfRootConstant>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_smi(self, ptr: Ptr<BranchIfSmi>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_to_boolean_true(
        self,
        ptr: Ptr<BranchIfToBooleanTrue>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_typed_array_bounds(
        self,
        ptr: Ptr<BranchIfTypedArrayBounds>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_uint32_compare(self, ptr: Ptr<BranchIfUint32Compare>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_undefined_or_null(
        self,
        ptr: Ptr<BranchIfUndefinedOrNull>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_branch_if_undetectable(self, ptr: Ptr<BranchIfUndetectable>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_builtin_string_from_char_code(
        self,
        ptr: Ptr<BuiltinStringFromCharCode>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_builtin_string_prototype_char_code_or_code_point_at(
        self,
        ptr: Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call(self, ptr: Ptr<Call>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_builtin(self, ptr: Ptr<CallBuiltin>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_forward_varargs(self, ptr: Ptr<CallForwardVarargs>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_known_api_function(self, ptr: Ptr<CallKnownApiFunction>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_known_builtin(self, ptr: Ptr<CallKnownBuiltin>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_known_js_function(self, ptr: Ptr<CallKnownJSFunction>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_runtime(self, ptr: Ptr<CallRuntime>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_self(self, ptr: Ptr<CallSelf>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_with_array_like(self, ptr: Ptr<CallWithArrayLike>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_call_with_spread(self, ptr: Ptr<CallWithSpread>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_change_float64_to_holey_float64(
        self,
        ptr: Ptr<ChangeFloat64ToHoleyFloat64>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_change_int32_to_float64(self, ptr: Ptr<ChangeInt32ToFloat64>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_change_int32_to_holey_float64(
        self,
        ptr: Ptr<ChangeInt32ToHoleyFloat64>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_change_int_ptr_to_float64(
        self,
        ptr: Ptr<ChangeIntPtrToFloat64>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_change_uint32_to_float64(self, ptr: Ptr<ChangeUint32ToFloat64>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_change_uint32_to_holey_float64(
        self,
        ptr: Ptr<ChangeUint32ToHoleyFloat64>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_cache_indices_not_cleared(
        self,
        ptr: Ptr<CheckCacheIndicesNotCleared>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_construct_result(self, ptr: Ptr<CheckConstructResult>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_derived_construct_result(
        self,
        ptr: Ptr<CheckDerivedConstructResult>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_detectable_callable(
        self,
        ptr: Ptr<CheckDetectableCallable>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_dynamic_value(self, ptr: Ptr<CheckDynamicValue>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_float64_is_smi(self, ptr: Ptr<CheckFloat64IsSmi>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_float64_same_value(self, ptr: Ptr<CheckFloat64SameValue>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_heap_object(self, ptr: Ptr<CheckHeapObject>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_holey_float64_is_smi(
        self,
        ptr: Ptr<CheckHoleyFloat64IsSmi>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_holey_float64_not_hole_or_undefined(
        self,
        ptr: Ptr<CheckHoleyFloat64NotHoleOrUndefined>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_homomorphic_map(self, ptr: Ptr<CheckHomomorphicMap>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_instance_type(self, ptr: Ptr<CheckInstanceType>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_int32_condition(self, ptr: Ptr<CheckInt32Condition>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_int32_is_smi(self, ptr: Ptr<CheckInt32IsSmi>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_int_ptr_is_smi(self, ptr: Ptr<CheckIntPtrIsSmi>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_js_data_view_bounds(
        self,
        ptr: Ptr<CheckJSDataViewBounds>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_js_receiver_or_null_or_undefined(
        self,
        ptr: Ptr<CheckJSReceiverOrNullOrUndefined>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_maglev_type(self, ptr: Ptr<CheckMaglevType>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_maps(self, ptr: Ptr<CheckMaps>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_maps_with_already_loaded_map(
        self,
        ptr: Ptr<CheckMapsWithAlreadyLoadedMap>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_maps_with_migration(
        self,
        ptr: Ptr<CheckMapsWithMigration>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_maps_with_migration_and_deopt(
        self,
        ptr: Ptr<CheckMapsWithMigrationAndDeopt>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_not_hole(self, ptr: Ptr<CheckNotHole>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_not_undefined(self, ptr: Ptr<CheckNotUndefined>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_number(self, ptr: Ptr<CheckNumber>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_smi(self, ptr: Ptr<CheckSmi>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_string(self, ptr: Ptr<CheckString>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_string_or_oddball(self, ptr: Ptr<CheckStringOrOddball>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_string_or_string_wrapper(
        self,
        ptr: Ptr<CheckStringOrStringWrapper>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_symbol(self, ptr: Ptr<CheckSymbol>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_typed_array_bounds(self, ptr: Ptr<CheckTypedArrayBounds>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_typed_array_valid(self, ptr: Ptr<CheckTypedArrayValid>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_uint32_is_smi(self, ptr: Ptr<CheckUint32IsSmi>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_value(self, ptr: Ptr<CheckValue>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_value_equals_int32(self, ptr: Ptr<CheckValueEqualsInt32>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_check_value_equals_string(
        self,
        ptr: Ptr<CheckValueEqualsString>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_float64_to_int32(self, ptr: Ptr<CheckedFloat64ToInt32>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_float64_to_smi_sized_int32(
        self,
        ptr: Ptr<CheckedFloat64ToSmiSizedInt32>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_float64_to_uint32(
        self,
        ptr: Ptr<CheckedFloat64ToUint32>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_holey_float64_to_float64(
        self,
        ptr: Ptr<CheckedHoleyFloat64ToFloat64>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_holey_float64_to_int32(
        self,
        ptr: Ptr<CheckedHoleyFloat64ToInt32>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_holey_float64_to_smi_sized_int32(
        self,
        ptr: Ptr<CheckedHoleyFloat64ToSmiSizedInt32>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_holey_float64_to_uint32(
        self,
        ptr: Ptr<CheckedHoleyFloat64ToUint32>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_int32_to_uint32(self, ptr: Ptr<CheckedInt32ToUint32>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_int_ptr_to_int32(self, ptr: Ptr<CheckedIntPtrToInt32>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_int_ptr_to_uint32(
        self,
        ptr: Ptr<CheckedIntPtrToUint32>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_internalized_string(
        self,
        ptr: Ptr<CheckedInternalizedString>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_number_or_oddball_to_float64(
        self,
        ptr: Ptr<CheckedNumberOrOddballToFloat64>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_number_or_oddball_to_holey_float64(
        self,
        ptr: Ptr<CheckedNumberOrOddballToHoleyFloat64>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_number_or_oddball_to_uint8_clamped(
        self,
        ptr: Ptr<CheckedNumberOrOddballToUint8Clamped>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_number_to_float64(
        self,
        ptr: Ptr<CheckedNumberToFloat64>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_number_to_int32(self, ptr: Ptr<CheckedNumberToInt32>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_object_to_index(self, ptr: Ptr<CheckedObjectToIndex>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_decrement(self, ptr: Ptr<CheckedSmiDecrement>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_increment(self, ptr: Ptr<CheckedSmiIncrement>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_sized_int32(self, ptr: Ptr<CheckedSmiSizedInt32>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_tag_float64(self, ptr: Ptr<CheckedSmiTagFloat64>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_tag_holey_float64(
        self,
        ptr: Ptr<CheckedSmiTagHoleyFloat64>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_tag_int32(self, ptr: Ptr<CheckedSmiTagInt32>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_tag_int_ptr(self, ptr: Ptr<CheckedSmiTagIntPtr>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_tag_uint32(self, ptr: Ptr<CheckedSmiTagUint32>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_untag(self, ptr: Ptr<CheckedSmiUntag>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checked_uint32_to_int32(self, ptr: Ptr<CheckedUint32ToInt32>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_checkpointed_jump(self, ptr: Ptr<CheckpointedJump>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_cons_string_map(self, ptr: Ptr<ConsStringMap>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_constant_gap_move(self, ptr: Ptr<ConstantGapMove>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_construct(self, ptr: Ptr<Construct>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_construct_forward_varargs(
        self,
        ptr: Ptr<ConstructForwardVarargs>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_construct_with_spread(self, ptr: Ptr<ConstructWithSpread>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_convert_hole_to_undefined(
        self,
        ptr: Ptr<ConvertHoleToUndefined>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_convert_receiver(self, ptr: Ptr<ConvertReceiver>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_array_literal(self, ptr: Ptr<CreateArrayLiteral>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_closure(self, ptr: Ptr<CreateClosure>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_fast_array_elements(
        self,
        ptr: Ptr<CreateFastArrayElements>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_function_context(self, ptr: Ptr<CreateFunctionContext>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_object_literal(self, ptr: Ptr<CreateObjectLiteral>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_regexp_literal(self, ptr: Ptr<CreateRegExpLiteral>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_shallow_array_literal(
        self,
        ptr: Ptr<CreateShallowArrayLiteral>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_create_shallow_object_literal(
        self,
        ptr: Ptr<CreateShallowObjectLiteral>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_dead(self, ptr: Ptr<Dead>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_dead_value(self, ptr: Ptr<DeadValue>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_debug_break(self, ptr: Ptr<DebugBreak>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_define_keyed_own_generic(self, ptr: Ptr<DefineKeyedOwnGeneric>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_define_named_own_generic(self, ptr: Ptr<DefineNamedOwnGeneric>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_delete_property(self, ptr: Ptr<DeleteProperty>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_deopt(self, ptr: Ptr<Deopt>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_ensure_writable_fast_elements(
        self,
        ptr: Ptr<EnsureWritableFastElements>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_extend_properties_backing_store(
        self,
        ptr: Ptr<ExtendPropertiesBackingStore>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_fast_create_closure(self, ptr: Ptr<FastCreateClosure>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_abs(self, ptr: Ptr<Float64Abs>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_add(self, ptr: Ptr<Float64Add>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_compare(self, ptr: Ptr<Float64Compare>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_constant(self, ptr: Ptr<Float64Constant>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_count_leading_zeros(
        self,
        ptr: Ptr<Float64CountLeadingZeros>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_divide(self, ptr: Ptr<Float64Divide>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_exponentiate(self, ptr: Ptr<Float64Exponentiate>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_ieee754_binary(self, ptr: Ptr<Float64Ieee754Binary>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_ieee754_unary(self, ptr: Ptr<Float64Ieee754Unary>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_max(self, ptr: Ptr<Float64Max>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_min(self, ptr: Ptr<Float64Min>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_modulus(self, ptr: Ptr<Float64Modulus>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_multiply(self, ptr: Ptr<Float64Multiply>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_negate(self, ptr: Ptr<Float64Negate>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_round(self, ptr: Ptr<Float64Round>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_round_to_float32(self, ptr: Ptr<Float64RoundToFloat32>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_same_value(self, ptr: Ptr<Float64SameValue>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_speculate_safe_add(
        self,
        ptr: Ptr<Float64SpeculateSafeAdd>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_sqrt(self, ptr: Ptr<Float64Sqrt>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_subtract(self, ptr: Ptr<Float64Subtract>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_to_boolean(self, ptr: Ptr<Float64ToBoolean>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_to_silenced_float64(
        self,
        ptr: Ptr<Float64ToSilencedFloat64>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_to_string(self, ptr: Ptr<Float64ToString>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_to_tagged(self, ptr: Ptr<Float64ToTagged>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_float64_to_uint8_clamped(self, ptr: Ptr<Float64ToUint8Clamped>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_for_in_next(self, ptr: Ptr<ForInNext>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_for_in_prepare(self, ptr: Ptr<ForInPrepare>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_fulfill_promise(self, ptr: Ptr<FulfillPromise>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_function_entry_stack_check(
        self,
        ptr: Ptr<FunctionEntryStackCheck>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_gap_move(self, ptr: Ptr<GapMove>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generator_restore_register(
        self,
        ptr: Ptr<GeneratorRestoreRegister>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_generator_store(self, ptr: Ptr<GeneratorStore>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_add(self, ptr: Ptr<GenericAdd>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_bitwise_and(self, ptr: Ptr<GenericBitwiseAnd>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_bitwise_not(self, ptr: Ptr<GenericBitwiseNot>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_bitwise_or(self, ptr: Ptr<GenericBitwiseOr>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_bitwise_xor(self, ptr: Ptr<GenericBitwiseXor>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_decrement(self, ptr: Ptr<GenericDecrement>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_divide(self, ptr: Ptr<GenericDivide>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_equal(self, ptr: Ptr<GenericEqual>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_exponentiate(self, ptr: Ptr<GenericExponentiate>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_greater_than(self, ptr: Ptr<GenericGreaterThan>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_greater_than_or_equal(
        self,
        ptr: Ptr<GenericGreaterThanOrEqual>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_increment(self, ptr: Ptr<GenericIncrement>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_less_than(self, ptr: Ptr<GenericLessThan>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_less_than_or_equal(
        self,
        ptr: Ptr<GenericLessThanOrEqual>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_modulus(self, ptr: Ptr<GenericModulus>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_multiply(self, ptr: Ptr<GenericMultiply>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_negate(self, ptr: Ptr<GenericNegate>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_shift_left(self, ptr: Ptr<GenericShiftLeft>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_shift_right(self, ptr: Ptr<GenericShiftRight>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_shift_right_logical(
        self,
        ptr: Ptr<GenericShiftRightLogical>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_strict_equal(self, ptr: Ptr<GenericStrictEqual>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_generic_subtract(self, ptr: Ptr<GenericSubtract>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_get_continuation_preserved_embedder_data(
        self,
        ptr: Ptr<GetContinuationPreservedEmbedderData>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_get_iterator(self, ptr: Ptr<GetIterator>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_get_keyed_generic(self, ptr: Ptr<GetKeyedGeneric>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_get_second_returned_value(
        self,
        ptr: Ptr<GetSecondReturnedValue>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_get_template_object(self, ptr: Ptr<GetTemplateObject>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_handle_no_heap_writes_interrupt(
        self,
        ptr: Ptr<HandleNoHeapWritesInterrupt>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_has_in_prototype_chain(self, ptr: Ptr<HasInPrototypeChain>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_heap_constant(self, ptr: Ptr<HeapConstant>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_holey_float64_constant(self, ptr: Ptr<HoleyFloat64Constant>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_holey_float64_is_undefined_or_hole(
        self,
        ptr: Ptr<HoleyFloat64IsUndefinedOrHole>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_holey_float64_to_tagged(self, ptr: Ptr<HoleyFloat64ToTagged>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_identity(self, ptr: Ptr<Identity>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_initial_value(self, ptr: Ptr<InitialValue>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_inlined_allocation(self, ptr: Ptr<InlinedAllocation>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_abs_with_overflow(self, ptr: Ptr<Int32AbsWithOverflow>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_add(self, ptr: Ptr<Int32Add>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_add_with_overflow(self, ptr: Ptr<Int32AddWithOverflow>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_bitwise_and(self, ptr: Ptr<Int32BitwiseAnd>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_bitwise_not(self, ptr: Ptr<Int32BitwiseNot>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_bitwise_or(self, ptr: Ptr<Int32BitwiseOr>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_bitwise_xor(self, ptr: Ptr<Int32BitwiseXor>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_compare(self, ptr: Ptr<Int32Compare>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_constant(self, ptr: Ptr<Int32Constant>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_count_leading_zeros(
        self,
        ptr: Ptr<Int32CountLeadingZeros>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_decrement(self, ptr: Ptr<Int32Decrement>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_decrement_with_overflow(
        self,
        ptr: Ptr<Int32DecrementWithOverflow>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_divide(self, ptr: Ptr<Int32Divide>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_divide_with_overflow(
        self,
        ptr: Ptr<Int32DivideWithOverflow>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_increment(self, ptr: Ptr<Int32Increment>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_increment_with_overflow(
        self,
        ptr: Ptr<Int32IncrementWithOverflow>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_modulus_with_overflow(
        self,
        ptr: Ptr<Int32ModulusWithOverflow>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_multiply(self, ptr: Ptr<Int32Multiply>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_multiply_overflown_bits(
        self,
        ptr: Ptr<Int32MultiplyOverflownBits>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_multiply_with_overflow(
        self,
        ptr: Ptr<Int32MultiplyWithOverflow>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_negate_with_overflow(
        self,
        ptr: Ptr<Int32NegateWithOverflow>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_shift_left(self, ptr: Ptr<Int32ShiftLeft>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_shift_right(self, ptr: Ptr<Int32ShiftRight>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_shift_right_logical(
        self,
        ptr: Ptr<Int32ShiftRightLogical>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_subtract(self, ptr: Ptr<Int32Subtract>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_subtract_with_overflow(
        self,
        ptr: Ptr<Int32SubtractWithOverflow>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_to_boolean(self, ptr: Ptr<Int32ToBoolean>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_to_number(self, ptr: Ptr<Int32ToNumber>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_to_string(self, ptr: Ptr<Int32ToString>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int32_to_uint8_clamped(self, ptr: Ptr<Int32ToUint8Clamped>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int_ptr_constant(self, ptr: Ptr<IntPtrConstant>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int_ptr_to_boolean(self, ptr: Ptr<IntPtrToBoolean>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_int_ptr_to_number(self, ptr: Ptr<IntPtrToNumber>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_jump(self, ptr: Ptr<Jump>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_jump_loop(self, ptr: Ptr<JumpLoop>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_context_slot(self, ptr: Ptr<LoadContextSlot>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_context_slot_no_cells(
        self,
        ptr: Ptr<LoadContextSlotNoCells>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_data_view_byte_length(
        self,
        ptr: Ptr<LoadDataViewByteLength>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_data_view_data_pointer(
        self,
        ptr: Ptr<LoadDataViewDataPointer>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_dictionary_field(self, ptr: Ptr<LoadDictionaryField>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_double_constant_typed_array_element(
        self,
        ptr: Ptr<LoadDoubleConstantTypedArrayElement>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_double_data_view_element(
        self,
        ptr: Ptr<LoadDoubleDataViewElement>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_double_typed_array_element(
        self,
        ptr: Ptr<LoadDoubleTypedArrayElement>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_enum_cache_length(self, ptr: Ptr<LoadEnumCacheLength>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_fixed_array_element(self, ptr: Ptr<LoadFixedArrayElement>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_fixed_double_array_element(
        self,
        ptr: Ptr<LoadFixedDoubleArrayElement>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_float64(self, ptr: Ptr<LoadFloat64>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_global(self, ptr: Ptr<LoadGlobal>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_holey_fixed_double_array_element(
        self,
        ptr: Ptr<LoadHoleyFixedDoubleArrayElement>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_int32(self, ptr: Ptr<LoadInt32>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_int32_data_view_element(
        self,
        ptr: Ptr<LoadInt32DataViewElement>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_named_from_super_generic(
        self,
        ptr: Ptr<LoadNamedFromSuperGeneric>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_named_generic(self, ptr: Ptr<LoadNamedGeneric>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_signed_int_constant_typed_array_element(
        self,
        ptr: Ptr<LoadSignedIntConstantTypedArrayElement>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_signed_int_typed_array_element(
        self,
        ptr: Ptr<LoadSignedIntTypedArrayElement>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_tagged_field(self, ptr: Ptr<LoadTaggedField>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_tagged_field_by_field_index(
        self,
        ptr: Ptr<LoadTaggedFieldByFieldIndex>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_typed_array_length(self, ptr: Ptr<LoadTypedArrayLength>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_uint32_data_view_element(
        self,
        ptr: Ptr<LoadUint32DataViewElement>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_unsigned_int_constant_typed_array_element(
        self,
        ptr: Ptr<LoadUnsignedIntConstantTypedArrayElement>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_load_unsigned_int_typed_array_element(
        self,
        ptr: Ptr<LoadUnsignedIntTypedArrayElement>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_logical_not(self, ptr: Ptr<LogicalNot>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_major_gc_for_compiler_testing(
        self,
        ptr: Ptr<MajorGCForCompilerTesting>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_map_prototype_get(self, ptr: Ptr<MapPrototypeGet>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_map_prototype_get_int32_key(
        self,
        ptr: Ptr<MapPrototypeGetInt32Key>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_maybe_grow_fast_elements(self, ptr: Ptr<MaybeGrowFastElements>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_migrate_map_if_needed(self, ptr: Ptr<MigrateMapIfNeeded>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_new_cons_string(self, ptr: Ptr<NewConsString>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_number_to_string(self, ptr: Ptr<NumberToString>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_object_is_array(self, ptr: Ptr<ObjectIsArray>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_phi(self, ptr: Ptr<Phi>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_process_wasm_argument(self, ptr: Ptr<ProcessWasmArgument>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_reduce_interrupt_budget_for_loop(
        self,
        ptr: Ptr<ReduceInterruptBudgetForLoop>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_reduce_interrupt_budget_for_return(
        self,
        ptr: Ptr<ReduceInterruptBudgetForReturn>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_register_input(self, ptr: Ptr<RegisterInput>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_rest_length(self, ptr: Ptr<RestLength>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_retain(self, ptr: Ptr<Retain>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_return(self, ptr: Ptr<Return>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_returned_value(self, ptr: Ptr<ReturnedValue>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_root_constant(self, ptr: Ptr<RootConstant>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_set_continuation_preserved_embedder_data(
        self,
        ptr: Ptr<SetContinuationPreservedEmbedderData>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_set_keyed_generic(self, ptr: Ptr<SetKeyedGeneric>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_set_named_generic(self, ptr: Ptr<SetNamedGeneric>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_set_pending_message(self, ptr: Ptr<SetPendingMessage>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_set_prototype_has(self, ptr: Ptr<SetPrototypeHas>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_smi_constant(self, ptr: Ptr<SmiConstant>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_smi_to_string(self, ptr: Ptr<SmiToString>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_context_slot_with_write_barrier(
        self,
        ptr: Ptr<StoreContextSlotWithWriteBarrier>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_double_constant_typed_array_element(
        self,
        ptr: Ptr<StoreDoubleConstantTypedArrayElement>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_double_data_view_element(
        self,
        ptr: Ptr<StoreDoubleDataViewElement>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_double_typed_array_element(
        self,
        ptr: Ptr<StoreDoubleTypedArrayElement>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_fixed_array_element_no_write_barrier(
        self,
        ptr: Ptr<StoreFixedArrayElementNoWriteBarrier>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_fixed_array_element_with_write_barrier(
        self,
        ptr: Ptr<StoreFixedArrayElementWithWriteBarrier>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_fixed_double_array_element(
        self,
        ptr: Ptr<StoreFixedDoubleArrayElement>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_fixed_double_array_hole(
        self,
        ptr: Ptr<StoreFixedDoubleArrayHole>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_fixed_holey_double_array_element(
        self,
        ptr: Ptr<StoreFixedHoleyDoubleArrayElement>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_float64(self, ptr: Ptr<StoreFloat64>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_float64_context_cell(
        self,
        ptr: Ptr<StoreFloat64ContextCell>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_global(self, ptr: Ptr<StoreGlobal>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_in_array_literal_generic(
        self,
        ptr: Ptr<StoreInArrayLiteralGeneric>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_int32(self, ptr: Ptr<StoreInt32>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_int32_context_cell(self, ptr: Ptr<StoreInt32ContextCell>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_int32_data_view_element(
        self,
        ptr: Ptr<StoreInt32DataViewElement>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_int_constant_typed_array_element(
        self,
        ptr: Ptr<StoreIntConstantTypedArrayElement>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_int_typed_array_element(
        self,
        ptr: Ptr<StoreIntTypedArrayElement>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_map(self, ptr: Ptr<StoreMap>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_smi_context_cell(self, ptr: Ptr<StoreSmiContextCell>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_tagged_field_no_write_barrier(
        self,
        ptr: Ptr<StoreTaggedFieldNoWriteBarrier>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_tagged_field_with_write_barrier(
        self,
        ptr: Ptr<StoreTaggedFieldWithWriteBarrier>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_store_trusted_pointer_field_with_write_barrier(
        self,
        ptr: Ptr<StoreTrustedPointerFieldWithWriteBarrier>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_at(self, ptr: Ptr<StringAt>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_concat(self, ptr: Ptr<StringConcat>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_equal(self, ptr: Ptr<StringEqual>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_index_of(self, ptr: Ptr<StringIndexOf>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_length(self, ptr: Ptr<StringLength>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_locale_compare_intl(
        self,
        ptr: Ptr<StringLocaleCompareIntl>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_slice(self, ptr: Ptr<StringSlice>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_string_substring(self, ptr: Ptr<StringSubstring>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_switch(self, ptr: Ptr<Switch>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_tagged_count_leading_zeros(
        self,
        ptr: Ptr<TaggedCountLeadingZeros>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_tagged_equal(self, ptr: Ptr<TaggedEqual>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_tagged_index_constant(self, ptr: Ptr<TaggedIndexConstant>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_tagged_not_equal(self, ptr: Ptr<TaggedNotEqual>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_test_instance_of(self, ptr: Ptr<TestInstanceOf>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_test_type_of(self, ptr: Ptr<TestTypeOf>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_test_undetectable(self, ptr: Ptr<TestUndetectable>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_throw(self, ptr: Ptr<Throw>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_throw_if_not_callable(self, ptr: Ptr<ThrowIfNotCallable>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_throw_if_not_super_constructor(
        self,
        ptr: Ptr<ThrowIfNotSuperConstructor>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_throw_reference_error_if_tdz_hole(
        self,
        ptr: Ptr<ThrowReferenceErrorIfTdzHole>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_throw_super_already_called_if_not_tdz_hole(
        self,
        ptr: Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_throw_super_not_called_if_tdz_hole(
        self,
        ptr: Ptr<ThrowSuperNotCalledIfTdzHole>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_to_boolean(self, ptr: Ptr<ToBoolean>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_to_boolean_logical_not(self, ptr: Ptr<ToBooleanLogicalNot>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_to_name(self, ptr: Ptr<ToName>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_to_number_or_numeric(self, ptr: Ptr<ToNumberOrNumeric>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_to_object(self, ptr: Ptr<ToObject>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_to_string(self, ptr: Ptr<ToString>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_transition_and_store_array_element(
        self,
        ptr: Ptr<TransitionAndStoreArrayElement>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_transition_elements_kind(
        self,
        ptr: Ptr<TransitionElementsKind>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_transition_elements_kind_or_check_map(
        self,
        ptr: Ptr<TransitionElementsKindOrCheckMap>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_trap(self, ptr: Ptr<Trap>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_truncate_checked_number_as_safe_int_to_int32(
        self,
        ptr: Ptr<TruncateCheckedNumberAsSafeIntToInt32>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_truncate_checked_number_or_oddball_to_int32(
        self,
        ptr: Ptr<TruncateCheckedNumberOrOddballToInt32>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_truncate_float64_as_safe_int_to_int32(
        self,
        ptr: Ptr<TruncateFloat64AsSafeIntToInt32>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_truncate_float64_to_int32(
        self,
        ptr: Ptr<TruncateFloat64ToInt32>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_truncate_holey_float64_as_safe_int_to_int32(
        self,
        ptr: Ptr<TruncateHoleyFloat64AsSafeIntToInt32>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_truncate_holey_float64_to_int32(
        self,
        ptr: Ptr<TruncateHoleyFloat64ToInt32>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_truncate_uint32_to_int32(self, ptr: Ptr<TruncateUint32ToInt32>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_truncate_unsafe_number_as_safe_int_to_int32(
        self,
        ptr: Ptr<TruncateUnsafeNumberAsSafeIntToInt32>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_truncate_unsafe_number_or_oddball_to_int32(
        self,
        ptr: Ptr<TruncateUnsafeNumberOrOddballToInt32>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_trusted_constant(self, ptr: Ptr<TrustedConstant>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_turbofan_static_assert(self, ptr: Ptr<TurbofanStaticAssert>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_uint32_constant(self, ptr: Ptr<Uint32Constant>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_uint32_to_number(self, ptr: Ptr<Uint32ToNumber>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_uint32_to_uint8_clamped(self, ptr: Ptr<Uint32ToUint8Clamped>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_float64_to_holey_float64(
        self,
        ptr: Ptr<UnsafeFloat64ToHoleyFloat64>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_float64_to_int32(self, ptr: Ptr<UnsafeFloat64ToInt32>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_holey_float64_to_float64(
        self,
        ptr: Ptr<UnsafeHoleyFloat64ToFloat64>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_holey_float64_to_int32(
        self,
        ptr: Ptr<UnsafeHoleyFloat64ToInt32>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_int32_to_uint32(self, ptr: Ptr<UnsafeInt32ToUint32>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_number_or_oddball_to_float64(
        self,
        ptr: Ptr<UnsafeNumberOrOddballToFloat64>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_number_or_oddball_to_holey_float64(
        self,
        ptr: Ptr<UnsafeNumberOrOddballToHoleyFloat64>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData }, ptr.base.base.p(), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_number_to_float64(self, ptr: Ptr<UnsafeNumberToFloat64>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_smi_tag_float64(self, ptr: Ptr<UnsafeSmiTagFloat64>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_smi_tag_holey_float64(
        self,
        ptr: Ptr<UnsafeSmiTagHoleyFloat64>,
        seed: usize,
    ) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_smi_tag_int32(self, ptr: Ptr<UnsafeSmiTagInt32>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_smi_tag_int_ptr(self, ptr: Ptr<UnsafeSmiTagIntPtr>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_smi_tag_uint32(self, ptr: Ptr<UnsafeSmiTagUint32>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unsafe_smi_untag(self, ptr: Ptr<UnsafeSmiUntag>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_unwrap_string_wrapper(self, ptr: Ptr<UnwrapStringWrapper>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_update_js_array_length(self, ptr: Ptr<UpdateJSArrayLength>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_weak_map_prototype_get(self, ptr: Ptr<WeakMapPrototypeGet>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<NodeBase>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.base.base.p(),
            seed,
        )
    }
}

impl HashEqHash<Ptr<ValueNode>> {
    #[inline]
    pub unsafe fn hash_with_seed_checked_smi_sized_int32(self, ptr: Ptr<CheckedSmiSizedInt32>, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash(
            Hash::<Ptr<ValueNode>> { _empty: 0, _of: PhantomData },
            ptr.base.base.base.base.p(),
            seed,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEqEq<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> HashEqEq<Ptr<T>> {
    #[inline]
    pub unsafe fn call(self, a: Ptr<T>, b: Ptr<T>) -> bool { a == b }

    #[inline]
    pub unsafe fn call_ptr<U: Copy>(self, a: Ptr<T>, b: Ptr<U>) -> bool { a == b.cast() }
}

impl HashEqEq<Ptr<Isolate>> {
    #[inline]
    pub unsafe fn call_ptrrtcvoid(self, a: Ptr<Isolate>, b: Ptr<Ptr<rt::c_void>>) -> bool { a.is_null() }
}

impl HashEqEq<Ptr<NodeBase>> {
    #[inline]
    pub unsafe fn call_abort(self, a: Ptr<NodeBase>, b: Ptr<Abort>) -> bool { a == b.base.base.base.base.base.base.p() }

    #[inline]
    pub unsafe fn call_allocate_elements_array(self, a: Ptr<NodeBase>, b: Ptr<AllocateElementsArray>) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_allocation_block(self, a: Ptr<NodeBase>, b: Ptr<AllocationBlock>) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_arguments_elements(self, a: Ptr<NodeBase>, b: Ptr<ArgumentsElements>) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_arguments_length(self, a: Ptr<NodeBase>, b: Ptr<ArgumentsLength>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_assert_escape_analysis_elided(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<AssertEscapeAnalysisElided>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_assert_int32(self, a: Ptr<NodeBase>, b: Ptr<AssertInt32>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_assert_peeled(self, a: Ptr<NodeBase>, b: Ptr<AssertPeeled>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_assert_range_float64(self, a: Ptr<NodeBase>, b: Ptr<AssertRangeFloat64>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_assert_range_int32(self, a: Ptr<NodeBase>, b: Ptr<AssertRangeInt32>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_assume_map(self, a: Ptr<NodeBase>, b: Ptr<AssumeMap>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_assume_type(self, a: Ptr<NodeBase>, b: Ptr<AssumeType>) -> bool { a == b.base.base.base.p() }

    #[inline]
    pub unsafe fn call_bigint_binary_operation(self, a: Ptr<NodeBase>, b: Ptr<BigIntBinaryOperation>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_bigint_compare(self, a: Ptr<NodeBase>, b: Ptr<BigIntCompare>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_bigint_negate(self, a: Ptr<NodeBase>, b: Ptr<BigIntNegate>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_branch_if_float64_compare(self, a: Ptr<NodeBase>, b: Ptr<BranchIfFloat64Compare>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_branch_if_float64_is_hole(self, a: Ptr<NodeBase>, b: Ptr<BranchIfFloat64IsHole>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_branch_if_float64_is_undefined_or_hole(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<BranchIfFloat64IsUndefinedOrHole>,
    ) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_branch_if_float64_to_boolean_true(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<BranchIfFloat64ToBooleanTrue>,
    ) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_branch_if_holey_float64_to_boolean_true(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<BranchIfHoleyFloat64ToBooleanTrue>,
    ) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_branch_if_int32_bitwise_and_non_zero(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<BranchIfInt32BitwiseAndNonZero>,
    ) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_branch_if_int32_compare(self, a: Ptr<NodeBase>, b: Ptr<BranchIfInt32Compare>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_branch_if_int32_to_boolean_true(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<BranchIfInt32ToBooleanTrue>,
    ) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_branch_if_int_ptr_to_boolean_true(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<BranchIfIntPtrToBooleanTrue>,
    ) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_branch_if_js_receiver(self, a: Ptr<NodeBase>, b: Ptr<BranchIfJSReceiver>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_branch_if_reference_equal(self, a: Ptr<NodeBase>, b: Ptr<BranchIfReferenceEqual>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_branch_if_root_constant(self, a: Ptr<NodeBase>, b: Ptr<BranchIfRootConstant>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_branch_if_smi(self, a: Ptr<NodeBase>, b: Ptr<BranchIfSmi>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_branch_if_to_boolean_true(self, a: Ptr<NodeBase>, b: Ptr<BranchIfToBooleanTrue>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_branch_if_typed_array_bounds(self, a: Ptr<NodeBase>, b: Ptr<BranchIfTypedArrayBounds>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_branch_if_uint32_compare(self, a: Ptr<NodeBase>, b: Ptr<BranchIfUint32Compare>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_branch_if_undefined_or_null(self, a: Ptr<NodeBase>, b: Ptr<BranchIfUndefinedOrNull>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_branch_if_undetectable(self, a: Ptr<NodeBase>, b: Ptr<BranchIfUndetectable>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_builtin_string_from_char_code(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<BuiltinStringFromCharCode>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_builtin_string_prototype_char_code_or_code_point_at(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_call(self, a: Ptr<NodeBase>, b: Ptr<Call>) -> bool { a == b.base.base.p() }

    #[inline]
    pub unsafe fn call_call_builtin(self, a: Ptr<NodeBase>, b: Ptr<CallBuiltin>) -> bool { a == b.base.base.p() }

    #[inline]
    pub unsafe fn call_call_forward_varargs(self, a: Ptr<NodeBase>, b: Ptr<CallForwardVarargs>) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_call_known_api_function(self, a: Ptr<NodeBase>, b: Ptr<CallKnownApiFunction>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_call_known_builtin(self, a: Ptr<NodeBase>, b: Ptr<CallKnownBuiltin>) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_call_known_js_function(self, a: Ptr<NodeBase>, b: Ptr<CallKnownJSFunction>) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_call_runtime(self, a: Ptr<NodeBase>, b: Ptr<CallRuntime>) -> bool { a == b.base.base.p() }

    #[inline]
    pub unsafe fn call_call_self(self, a: Ptr<NodeBase>, b: Ptr<CallSelf>) -> bool { a == b.base.base.p() }

    #[inline]
    pub unsafe fn call_call_with_array_like(self, a: Ptr<NodeBase>, b: Ptr<CallWithArrayLike>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_call_with_spread(self, a: Ptr<NodeBase>, b: Ptr<CallWithSpread>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_change_float64_to_holey_float64(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<ChangeFloat64ToHoleyFloat64>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_change_int32_to_float64(self, a: Ptr<NodeBase>, b: Ptr<ChangeInt32ToFloat64>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_change_int32_to_holey_float64(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<ChangeInt32ToHoleyFloat64>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_change_int_ptr_to_float64(self, a: Ptr<NodeBase>, b: Ptr<ChangeIntPtrToFloat64>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_change_uint32_to_float64(self, a: Ptr<NodeBase>, b: Ptr<ChangeUint32ToFloat64>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_change_uint32_to_holey_float64(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<ChangeUint32ToHoleyFloat64>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_cache_indices_not_cleared(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<CheckCacheIndicesNotCleared>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_construct_result(self, a: Ptr<NodeBase>, b: Ptr<CheckConstructResult>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_derived_construct_result(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<CheckDerivedConstructResult>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_detectable_callable(self, a: Ptr<NodeBase>, b: Ptr<CheckDetectableCallable>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_dynamic_value(self, a: Ptr<NodeBase>, b: Ptr<CheckDynamicValue>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_float64_is_smi(self, a: Ptr<NodeBase>, b: Ptr<CheckFloat64IsSmi>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_float64_same_value(self, a: Ptr<NodeBase>, b: Ptr<CheckFloat64SameValue>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_heap_object(self, a: Ptr<NodeBase>, b: Ptr<CheckHeapObject>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_holey_float64_is_smi(self, a: Ptr<NodeBase>, b: Ptr<CheckHoleyFloat64IsSmi>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_holey_float64_not_hole_or_undefined(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<CheckHoleyFloat64NotHoleOrUndefined>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_homomorphic_map(self, a: Ptr<NodeBase>, b: Ptr<CheckHomomorphicMap>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_instance_type(self, a: Ptr<NodeBase>, b: Ptr<CheckInstanceType>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_int32_condition(self, a: Ptr<NodeBase>, b: Ptr<CheckInt32Condition>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_int32_is_smi(self, a: Ptr<NodeBase>, b: Ptr<CheckInt32IsSmi>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_int_ptr_is_smi(self, a: Ptr<NodeBase>, b: Ptr<CheckIntPtrIsSmi>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_js_data_view_bounds(self, a: Ptr<NodeBase>, b: Ptr<CheckJSDataViewBounds>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_js_receiver_or_null_or_undefined(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<CheckJSReceiverOrNullOrUndefined>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_maglev_type(self, a: Ptr<NodeBase>, b: Ptr<CheckMaglevType>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_maps(self, a: Ptr<NodeBase>, b: Ptr<CheckMaps>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_maps_with_already_loaded_map(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<CheckMapsWithAlreadyLoadedMap>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_maps_with_migration(self, a: Ptr<NodeBase>, b: Ptr<CheckMapsWithMigration>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_maps_with_migration_and_deopt(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<CheckMapsWithMigrationAndDeopt>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_not_hole(self, a: Ptr<NodeBase>, b: Ptr<CheckNotHole>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_not_undefined(self, a: Ptr<NodeBase>, b: Ptr<CheckNotUndefined>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_number(self, a: Ptr<NodeBase>, b: Ptr<CheckNumber>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_smi(self, a: Ptr<NodeBase>, b: Ptr<CheckSmi>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_string(self, a: Ptr<NodeBase>, b: Ptr<CheckString>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_string_or_oddball(self, a: Ptr<NodeBase>, b: Ptr<CheckStringOrOddball>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_string_or_string_wrapper(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<CheckStringOrStringWrapper>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_symbol(self, a: Ptr<NodeBase>, b: Ptr<CheckSymbol>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_typed_array_bounds(self, a: Ptr<NodeBase>, b: Ptr<CheckTypedArrayBounds>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_typed_array_valid(self, a: Ptr<NodeBase>, b: Ptr<CheckTypedArrayValid>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_uint32_is_smi(self, a: Ptr<NodeBase>, b: Ptr<CheckUint32IsSmi>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_value(self, a: Ptr<NodeBase>, b: Ptr<CheckValue>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_value_equals_int32(self, a: Ptr<NodeBase>, b: Ptr<CheckValueEqualsInt32>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_check_value_equals_string(self, a: Ptr<NodeBase>, b: Ptr<CheckValueEqualsString>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_float64_to_int32(self, a: Ptr<NodeBase>, b: Ptr<CheckedFloat64ToInt32>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_float64_to_smi_sized_int32(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<CheckedFloat64ToSmiSizedInt32>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_float64_to_uint32(self, a: Ptr<NodeBase>, b: Ptr<CheckedFloat64ToUint32>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_holey_float64_to_float64(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<CheckedHoleyFloat64ToFloat64>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_holey_float64_to_int32(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<CheckedHoleyFloat64ToInt32>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_holey_float64_to_smi_sized_int32(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<CheckedHoleyFloat64ToSmiSizedInt32>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_holey_float64_to_uint32(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<CheckedHoleyFloat64ToUint32>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_int32_to_uint32(self, a: Ptr<NodeBase>, b: Ptr<CheckedInt32ToUint32>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_int_ptr_to_int32(self, a: Ptr<NodeBase>, b: Ptr<CheckedIntPtrToInt32>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_int_ptr_to_uint32(self, a: Ptr<NodeBase>, b: Ptr<CheckedIntPtrToUint32>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_internalized_string(self, a: Ptr<NodeBase>, b: Ptr<CheckedInternalizedString>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_number_or_oddball_to_float64(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<CheckedNumberOrOddballToFloat64>,
    ) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_number_or_oddball_to_holey_float64(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<CheckedNumberOrOddballToHoleyFloat64>,
    ) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_number_or_oddball_to_uint8_clamped(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<CheckedNumberOrOddballToUint8Clamped>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_number_to_float64(self, a: Ptr<NodeBase>, b: Ptr<CheckedNumberToFloat64>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_number_to_int32(self, a: Ptr<NodeBase>, b: Ptr<CheckedNumberToInt32>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_object_to_index(self, a: Ptr<NodeBase>, b: Ptr<CheckedObjectToIndex>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_smi_decrement(self, a: Ptr<NodeBase>, b: Ptr<CheckedSmiDecrement>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_smi_increment(self, a: Ptr<NodeBase>, b: Ptr<CheckedSmiIncrement>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_smi_sized_int32(self, a: Ptr<NodeBase>, b: Ptr<CheckedSmiSizedInt32>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_smi_tag_float64(self, a: Ptr<NodeBase>, b: Ptr<CheckedSmiTagFloat64>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_smi_tag_holey_float64(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<CheckedSmiTagHoleyFloat64>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_smi_tag_int32(self, a: Ptr<NodeBase>, b: Ptr<CheckedSmiTagInt32>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_smi_tag_int_ptr(self, a: Ptr<NodeBase>, b: Ptr<CheckedSmiTagIntPtr>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_smi_tag_uint32(self, a: Ptr<NodeBase>, b: Ptr<CheckedSmiTagUint32>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_smi_untag(self, a: Ptr<NodeBase>, b: Ptr<CheckedSmiUntag>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checked_uint32_to_int32(self, a: Ptr<NodeBase>, b: Ptr<CheckedUint32ToInt32>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_checkpointed_jump(self, a: Ptr<NodeBase>, b: Ptr<CheckpointedJump>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_cons_string_map(self, a: Ptr<NodeBase>, b: Ptr<ConsStringMap>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_constant_gap_move(self, a: Ptr<NodeBase>, b: Ptr<ConstantGapMove>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_construct(self, a: Ptr<NodeBase>, b: Ptr<Construct>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_construct_forward_varargs(self, a: Ptr<NodeBase>, b: Ptr<ConstructForwardVarargs>) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_construct_with_spread(self, a: Ptr<NodeBase>, b: Ptr<ConstructWithSpread>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_convert_hole_to_undefined(self, a: Ptr<NodeBase>, b: Ptr<ConvertHoleToUndefined>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_convert_receiver(self, a: Ptr<NodeBase>, b: Ptr<ConvertReceiver>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_create_array_literal(self, a: Ptr<NodeBase>, b: Ptr<CreateArrayLiteral>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_create_closure(self, a: Ptr<NodeBase>, b: Ptr<CreateClosure>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_create_fast_array_elements(self, a: Ptr<NodeBase>, b: Ptr<CreateFastArrayElements>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_create_function_context(self, a: Ptr<NodeBase>, b: Ptr<CreateFunctionContext>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_create_object_literal(self, a: Ptr<NodeBase>, b: Ptr<CreateObjectLiteral>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_create_regexp_literal(self, a: Ptr<NodeBase>, b: Ptr<CreateRegExpLiteral>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_create_shallow_array_literal(self, a: Ptr<NodeBase>, b: Ptr<CreateShallowArrayLiteral>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_create_shallow_object_literal(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<CreateShallowObjectLiteral>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_dead(self, a: Ptr<NodeBase>, b: Ptr<Dead>) -> bool { a == b.base.base.base.base.base.p() }

    #[inline]
    pub unsafe fn call_dead_value(self, a: Ptr<NodeBase>, b: Ptr<DeadValue>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_debug_break(self, a: Ptr<NodeBase>, b: Ptr<DebugBreak>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_define_keyed_own_generic(self, a: Ptr<NodeBase>, b: Ptr<DefineKeyedOwnGeneric>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_define_named_own_generic(self, a: Ptr<NodeBase>, b: Ptr<DefineNamedOwnGeneric>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_delete_property(self, a: Ptr<NodeBase>, b: Ptr<DeleteProperty>) -> bool { a == b.base.base.p() }

    #[inline]
    pub unsafe fn call_deopt(self, a: Ptr<NodeBase>, b: Ptr<Deopt>) -> bool { a == b.base.base.base.base.base.base.p() }

    #[inline]
    pub unsafe fn call_ensure_writable_fast_elements(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<EnsureWritableFastElements>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_extend_properties_backing_store(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<ExtendPropertiesBackingStore>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_fast_create_closure(self, a: Ptr<NodeBase>, b: Ptr<FastCreateClosure>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_abs(self, a: Ptr<NodeBase>, b: Ptr<Float64Abs>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_add(self, a: Ptr<NodeBase>, b: Ptr<Float64Add>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_compare(self, a: Ptr<NodeBase>, b: Ptr<Float64Compare>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_constant(self, a: Ptr<NodeBase>, b: Ptr<Float64Constant>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_count_leading_zeros(self, a: Ptr<NodeBase>, b: Ptr<Float64CountLeadingZeros>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_divide(self, a: Ptr<NodeBase>, b: Ptr<Float64Divide>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_exponentiate(self, a: Ptr<NodeBase>, b: Ptr<Float64Exponentiate>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_ieee754_binary(self, a: Ptr<NodeBase>, b: Ptr<Float64Ieee754Binary>) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_ieee754_unary(self, a: Ptr<NodeBase>, b: Ptr<Float64Ieee754Unary>) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_max(self, a: Ptr<NodeBase>, b: Ptr<Float64Max>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_min(self, a: Ptr<NodeBase>, b: Ptr<Float64Min>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_modulus(self, a: Ptr<NodeBase>, b: Ptr<Float64Modulus>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_multiply(self, a: Ptr<NodeBase>, b: Ptr<Float64Multiply>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_negate(self, a: Ptr<NodeBase>, b: Ptr<Float64Negate>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_round(self, a: Ptr<NodeBase>, b: Ptr<Float64Round>) -> bool { a == b.base.base.p() }

    #[inline]
    pub unsafe fn call_float64_round_to_float32(self, a: Ptr<NodeBase>, b: Ptr<Float64RoundToFloat32>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_same_value(self, a: Ptr<NodeBase>, b: Ptr<Float64SameValue>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_speculate_safe_add(self, a: Ptr<NodeBase>, b: Ptr<Float64SpeculateSafeAdd>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_sqrt(self, a: Ptr<NodeBase>, b: Ptr<Float64Sqrt>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_subtract(self, a: Ptr<NodeBase>, b: Ptr<Float64Subtract>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_to_boolean(self, a: Ptr<NodeBase>, b: Ptr<Float64ToBoolean>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_to_silenced_float64(self, a: Ptr<NodeBase>, b: Ptr<Float64ToSilencedFloat64>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_to_string(self, a: Ptr<NodeBase>, b: Ptr<Float64ToString>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_to_tagged(self, a: Ptr<NodeBase>, b: Ptr<Float64ToTagged>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_float64_to_uint8_clamped(self, a: Ptr<NodeBase>, b: Ptr<Float64ToUint8Clamped>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_for_in_next(self, a: Ptr<NodeBase>, b: Ptr<ForInNext>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_for_in_prepare(self, a: Ptr<NodeBase>, b: Ptr<ForInPrepare>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_fulfill_promise(self, a: Ptr<NodeBase>, b: Ptr<FulfillPromise>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_function_entry_stack_check(self, a: Ptr<NodeBase>, b: Ptr<FunctionEntryStackCheck>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_gap_move(self, a: Ptr<NodeBase>, b: Ptr<GapMove>) -> bool { a == b.base.base.base.base.base.p() }

    #[inline]
    pub unsafe fn call_generator_restore_register(self, a: Ptr<NodeBase>, b: Ptr<GeneratorRestoreRegister>) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generator_store(self, a: Ptr<NodeBase>, b: Ptr<GeneratorStore>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_add(self, a: Ptr<NodeBase>, b: Ptr<GenericAdd>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_bitwise_and(self, a: Ptr<NodeBase>, b: Ptr<GenericBitwiseAnd>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_bitwise_not(self, a: Ptr<NodeBase>, b: Ptr<GenericBitwiseNot>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_bitwise_or(self, a: Ptr<NodeBase>, b: Ptr<GenericBitwiseOr>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_bitwise_xor(self, a: Ptr<NodeBase>, b: Ptr<GenericBitwiseXor>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_decrement(self, a: Ptr<NodeBase>, b: Ptr<GenericDecrement>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_divide(self, a: Ptr<NodeBase>, b: Ptr<GenericDivide>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_equal(self, a: Ptr<NodeBase>, b: Ptr<GenericEqual>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_exponentiate(self, a: Ptr<NodeBase>, b: Ptr<GenericExponentiate>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_greater_than(self, a: Ptr<NodeBase>, b: Ptr<GenericGreaterThan>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_greater_than_or_equal(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<GenericGreaterThanOrEqual>,
    ) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_increment(self, a: Ptr<NodeBase>, b: Ptr<GenericIncrement>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_less_than(self, a: Ptr<NodeBase>, b: Ptr<GenericLessThan>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_less_than_or_equal(self, a: Ptr<NodeBase>, b: Ptr<GenericLessThanOrEqual>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_modulus(self, a: Ptr<NodeBase>, b: Ptr<GenericModulus>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_multiply(self, a: Ptr<NodeBase>, b: Ptr<GenericMultiply>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_negate(self, a: Ptr<NodeBase>, b: Ptr<GenericNegate>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_shift_left(self, a: Ptr<NodeBase>, b: Ptr<GenericShiftLeft>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_shift_right(self, a: Ptr<NodeBase>, b: Ptr<GenericShiftRight>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_shift_right_logical(self, a: Ptr<NodeBase>, b: Ptr<GenericShiftRightLogical>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_strict_equal(self, a: Ptr<NodeBase>, b: Ptr<GenericStrictEqual>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_generic_subtract(self, a: Ptr<NodeBase>, b: Ptr<GenericSubtract>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_get_continuation_preserved_embedder_data(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<GetContinuationPreservedEmbedderData>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_get_iterator(self, a: Ptr<NodeBase>, b: Ptr<GetIterator>) -> bool { a == b.base.base.p() }

    #[inline]
    pub unsafe fn call_get_keyed_generic(self, a: Ptr<NodeBase>, b: Ptr<GetKeyedGeneric>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_get_second_returned_value(self, a: Ptr<NodeBase>, b: Ptr<GetSecondReturnedValue>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_get_template_object(self, a: Ptr<NodeBase>, b: Ptr<GetTemplateObject>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_handle_no_heap_writes_interrupt(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<HandleNoHeapWritesInterrupt>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_has_in_prototype_chain(self, a: Ptr<NodeBase>, b: Ptr<HasInPrototypeChain>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_heap_constant(self, a: Ptr<NodeBase>, b: Ptr<HeapConstant>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_holey_float64_constant(self, a: Ptr<NodeBase>, b: Ptr<HoleyFloat64Constant>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_holey_float64_is_undefined_or_hole(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<HoleyFloat64IsUndefinedOrHole>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_holey_float64_to_tagged(self, a: Ptr<NodeBase>, b: Ptr<HoleyFloat64ToTagged>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_identity(self, a: Ptr<NodeBase>, b: Ptr<Identity>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_initial_value(self, a: Ptr<NodeBase>, b: Ptr<InitialValue>) -> bool { a == b.base.base.p() }

    #[inline]
    pub unsafe fn call_inlined_allocation(self, a: Ptr<NodeBase>, b: Ptr<InlinedAllocation>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_abs_with_overflow(self, a: Ptr<NodeBase>, b: Ptr<Int32AbsWithOverflow>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_add(self, a: Ptr<NodeBase>, b: Ptr<Int32Add>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_add_with_overflow(self, a: Ptr<NodeBase>, b: Ptr<Int32AddWithOverflow>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_bitwise_and(self, a: Ptr<NodeBase>, b: Ptr<Int32BitwiseAnd>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_bitwise_not(self, a: Ptr<NodeBase>, b: Ptr<Int32BitwiseNot>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_bitwise_or(self, a: Ptr<NodeBase>, b: Ptr<Int32BitwiseOr>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_bitwise_xor(self, a: Ptr<NodeBase>, b: Ptr<Int32BitwiseXor>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_compare(self, a: Ptr<NodeBase>, b: Ptr<Int32Compare>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_constant(self, a: Ptr<NodeBase>, b: Ptr<Int32Constant>) -> bool { a == b.base.base.p() }

    #[inline]
    pub unsafe fn call_int32_count_leading_zeros(self, a: Ptr<NodeBase>, b: Ptr<Int32CountLeadingZeros>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_decrement(self, a: Ptr<NodeBase>, b: Ptr<Int32Decrement>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_decrement_with_overflow(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<Int32DecrementWithOverflow>,
    ) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_divide(self, a: Ptr<NodeBase>, b: Ptr<Int32Divide>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_divide_with_overflow(self, a: Ptr<NodeBase>, b: Ptr<Int32DivideWithOverflow>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_increment(self, a: Ptr<NodeBase>, b: Ptr<Int32Increment>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_increment_with_overflow(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<Int32IncrementWithOverflow>,
    ) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_modulus_with_overflow(self, a: Ptr<NodeBase>, b: Ptr<Int32ModulusWithOverflow>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_multiply(self, a: Ptr<NodeBase>, b: Ptr<Int32Multiply>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_multiply_overflown_bits(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<Int32MultiplyOverflownBits>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_multiply_with_overflow(self, a: Ptr<NodeBase>, b: Ptr<Int32MultiplyWithOverflow>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_negate_with_overflow(self, a: Ptr<NodeBase>, b: Ptr<Int32NegateWithOverflow>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_shift_left(self, a: Ptr<NodeBase>, b: Ptr<Int32ShiftLeft>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_shift_right(self, a: Ptr<NodeBase>, b: Ptr<Int32ShiftRight>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_shift_right_logical(self, a: Ptr<NodeBase>, b: Ptr<Int32ShiftRightLogical>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_subtract(self, a: Ptr<NodeBase>, b: Ptr<Int32Subtract>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_subtract_with_overflow(self, a: Ptr<NodeBase>, b: Ptr<Int32SubtractWithOverflow>) -> bool {
        a == b.base.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_to_boolean(self, a: Ptr<NodeBase>, b: Ptr<Int32ToBoolean>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_to_number(self, a: Ptr<NodeBase>, b: Ptr<Int32ToNumber>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_to_string(self, a: Ptr<NodeBase>, b: Ptr<Int32ToString>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int32_to_uint8_clamped(self, a: Ptr<NodeBase>, b: Ptr<Int32ToUint8Clamped>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int_ptr_constant(self, a: Ptr<NodeBase>, b: Ptr<IntPtrConstant>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int_ptr_to_boolean(self, a: Ptr<NodeBase>, b: Ptr<IntPtrToBoolean>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_int_ptr_to_number(self, a: Ptr<NodeBase>, b: Ptr<IntPtrToNumber>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_jump(self, a: Ptr<NodeBase>, b: Ptr<Jump>) -> bool { a == b.base.base.base.base.base.base.p() }

    #[inline]
    pub unsafe fn call_jump_loop(self, a: Ptr<NodeBase>, b: Ptr<JumpLoop>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_context_slot(self, a: Ptr<NodeBase>, b: Ptr<LoadContextSlot>) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_context_slot_no_cells(self, a: Ptr<NodeBase>, b: Ptr<LoadContextSlotNoCells>) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_data_view_byte_length(self, a: Ptr<NodeBase>, b: Ptr<LoadDataViewByteLength>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_data_view_data_pointer(self, a: Ptr<NodeBase>, b: Ptr<LoadDataViewDataPointer>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_dictionary_field(self, a: Ptr<NodeBase>, b: Ptr<LoadDictionaryField>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_double_constant_typed_array_element(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<LoadDoubleConstantTypedArrayElement>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_double_data_view_element(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<LoadDoubleDataViewElement>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_double_typed_array_element(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<LoadDoubleTypedArrayElement>,
    ) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_enum_cache_length(self, a: Ptr<NodeBase>, b: Ptr<LoadEnumCacheLength>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_fixed_array_element(self, a: Ptr<NodeBase>, b: Ptr<LoadFixedArrayElement>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_fixed_double_array_element(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<LoadFixedDoubleArrayElement>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_float64(self, a: Ptr<NodeBase>, b: Ptr<LoadFloat64>) -> bool { a == b.base.base.p() }

    #[inline]
    pub unsafe fn call_load_global(self, a: Ptr<NodeBase>, b: Ptr<LoadGlobal>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_holey_fixed_double_array_element(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<LoadHoleyFixedDoubleArrayElement>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_int32(self, a: Ptr<NodeBase>, b: Ptr<LoadInt32>) -> bool { a == b.base.base.p() }

    #[inline]
    pub unsafe fn call_load_int32_data_view_element(self, a: Ptr<NodeBase>, b: Ptr<LoadInt32DataViewElement>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_named_from_super_generic(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<LoadNamedFromSuperGeneric>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_named_generic(self, a: Ptr<NodeBase>, b: Ptr<LoadNamedGeneric>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_signed_int_constant_typed_array_element(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<LoadSignedIntConstantTypedArrayElement>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_signed_int_typed_array_element(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<LoadSignedIntTypedArrayElement>,
    ) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_tagged_field(self, a: Ptr<NodeBase>, b: Ptr<LoadTaggedField>) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_tagged_field_by_field_index(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<LoadTaggedFieldByFieldIndex>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_typed_array_length(self, a: Ptr<NodeBase>, b: Ptr<LoadTypedArrayLength>) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_uint32_data_view_element(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<LoadUint32DataViewElement>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_unsigned_int_constant_typed_array_element(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<LoadUnsignedIntConstantTypedArrayElement>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_load_unsigned_int_typed_array_element(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<LoadUnsignedIntTypedArrayElement>,
    ) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_logical_not(self, a: Ptr<NodeBase>, b: Ptr<LogicalNot>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_major_gc_for_compiler_testing(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<MajorGCForCompilerTesting>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_map_prototype_get(self, a: Ptr<NodeBase>, b: Ptr<MapPrototypeGet>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_map_prototype_get_int32_key(self, a: Ptr<NodeBase>, b: Ptr<MapPrototypeGetInt32Key>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_maybe_grow_fast_elements(self, a: Ptr<NodeBase>, b: Ptr<MaybeGrowFastElements>) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_migrate_map_if_needed(self, a: Ptr<NodeBase>, b: Ptr<MigrateMapIfNeeded>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_new_cons_string(self, a: Ptr<NodeBase>, b: Ptr<NewConsString>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_number_to_string(self, a: Ptr<NodeBase>, b: Ptr<NumberToString>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_object_is_array(self, a: Ptr<NodeBase>, b: Ptr<ObjectIsArray>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_phi(self, a: Ptr<NodeBase>, b: Ptr<Phi>) -> bool { a == b.base.base.p() }

    #[inline]
    pub unsafe fn call_process_wasm_argument(self, a: Ptr<NodeBase>, b: Ptr<ProcessWasmArgument>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_reduce_interrupt_budget_for_loop(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<ReduceInterruptBudgetForLoop>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_reduce_interrupt_budget_for_return(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<ReduceInterruptBudgetForReturn>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_register_input(self, a: Ptr<NodeBase>, b: Ptr<RegisterInput>) -> bool { a == b.base.base.p() }

    #[inline]
    pub unsafe fn call_rest_length(self, a: Ptr<NodeBase>, b: Ptr<RestLength>) -> bool { a == b.base.base.p() }

    #[inline]
    pub unsafe fn call_retain(self, a: Ptr<NodeBase>, b: Ptr<Retain>) -> bool { a == b.base.base.base.base.base.p() }

    #[inline]
    pub unsafe fn call_return(self, a: Ptr<NodeBase>, b: Ptr<Return>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_returned_value(self, a: Ptr<NodeBase>, b: Ptr<ReturnedValue>) -> bool {
        a == b.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_root_constant(self, a: Ptr<NodeBase>, b: Ptr<RootConstant>) -> bool { a == b.base.base.p() }

    #[inline]
    pub unsafe fn call_set_continuation_preserved_embedder_data(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<SetContinuationPreservedEmbedderData>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_set_keyed_generic(self, a: Ptr<NodeBase>, b: Ptr<SetKeyedGeneric>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_set_named_generic(self, a: Ptr<NodeBase>, b: Ptr<SetNamedGeneric>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_set_pending_message(self, a: Ptr<NodeBase>, b: Ptr<SetPendingMessage>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_set_prototype_has(self, a: Ptr<NodeBase>, b: Ptr<SetPrototypeHas>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_smi_constant(self, a: Ptr<NodeBase>, b: Ptr<SmiConstant>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_smi_to_string(self, a: Ptr<NodeBase>, b: Ptr<SmiToString>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_context_slot_with_write_barrier(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<StoreContextSlotWithWriteBarrier>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_double_constant_typed_array_element(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<StoreDoubleConstantTypedArrayElement>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_double_data_view_element(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<StoreDoubleDataViewElement>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_double_typed_array_element(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<StoreDoubleTypedArrayElement>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_fixed_array_element_no_write_barrier(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<StoreFixedArrayElementNoWriteBarrier>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_fixed_array_element_with_write_barrier(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<StoreFixedArrayElementWithWriteBarrier>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_fixed_double_array_element(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<StoreFixedDoubleArrayElement>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_fixed_double_array_hole(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<StoreFixedDoubleArrayHole>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_fixed_holey_double_array_element(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<StoreFixedHoleyDoubleArrayElement>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_float64(self, a: Ptr<NodeBase>, b: Ptr<StoreFloat64>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_float64_context_cell(self, a: Ptr<NodeBase>, b: Ptr<StoreFloat64ContextCell>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_global(self, a: Ptr<NodeBase>, b: Ptr<StoreGlobal>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_in_array_literal_generic(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<StoreInArrayLiteralGeneric>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_int32(self, a: Ptr<NodeBase>, b: Ptr<StoreInt32>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_int32_context_cell(self, a: Ptr<NodeBase>, b: Ptr<StoreInt32ContextCell>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_int32_data_view_element(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<StoreInt32DataViewElement>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_int_constant_typed_array_element(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<StoreIntConstantTypedArrayElement>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_int_typed_array_element(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<StoreIntTypedArrayElement>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_map(self, a: Ptr<NodeBase>, b: Ptr<StoreMap>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_smi_context_cell(self, a: Ptr<NodeBase>, b: Ptr<StoreSmiContextCell>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_tagged_field_no_write_barrier(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<StoreTaggedFieldNoWriteBarrier>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_tagged_field_with_write_barrier(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<StoreTaggedFieldWithWriteBarrier>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_store_trusted_pointer_field_with_write_barrier(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<StoreTrustedPointerFieldWithWriteBarrier>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_string_at(self, a: Ptr<NodeBase>, b: Ptr<StringAt>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_string_concat(self, a: Ptr<NodeBase>, b: Ptr<StringConcat>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_string_equal(self, a: Ptr<NodeBase>, b: Ptr<StringEqual>) -> bool { a == b.base.base.p() }

    #[inline]
    pub unsafe fn call_string_index_of(self, a: Ptr<NodeBase>, b: Ptr<StringIndexOf>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_string_length(self, a: Ptr<NodeBase>, b: Ptr<StringLength>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_string_locale_compare_intl(self, a: Ptr<NodeBase>, b: Ptr<StringLocaleCompareIntl>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_string_slice(self, a: Ptr<NodeBase>, b: Ptr<StringSlice>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_string_substring(self, a: Ptr<NodeBase>, b: Ptr<StringSubstring>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_switch(self, a: Ptr<NodeBase>, b: Ptr<Switch>) -> bool { a == b.base.base.base.base.base.p() }

    #[inline]
    pub unsafe fn call_tagged_count_leading_zeros(self, a: Ptr<NodeBase>, b: Ptr<TaggedCountLeadingZeros>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_tagged_equal(self, a: Ptr<NodeBase>, b: Ptr<TaggedEqual>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_tagged_index_constant(self, a: Ptr<NodeBase>, b: Ptr<TaggedIndexConstant>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_tagged_not_equal(self, a: Ptr<NodeBase>, b: Ptr<TaggedNotEqual>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_test_instance_of(self, a: Ptr<NodeBase>, b: Ptr<TestInstanceOf>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_test_type_of(self, a: Ptr<NodeBase>, b: Ptr<TestTypeOf>) -> bool { a == b.base.base.p() }

    #[inline]
    pub unsafe fn call_test_undetectable(self, a: Ptr<NodeBase>, b: Ptr<TestUndetectable>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_throw(self, a: Ptr<NodeBase>, b: Ptr<Throw>) -> bool { a == b.base.base.base.base.base.base.p() }

    #[inline]
    pub unsafe fn call_throw_if_not_callable(self, a: Ptr<NodeBase>, b: Ptr<ThrowIfNotCallable>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_throw_if_not_super_constructor(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<ThrowIfNotSuperConstructor>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_throw_reference_error_if_tdz_hole(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<ThrowReferenceErrorIfTdzHole>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_throw_super_already_called_if_not_tdz_hole(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_throw_super_not_called_if_tdz_hole(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<ThrowSuperNotCalledIfTdzHole>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_to_boolean(self, a: Ptr<NodeBase>, b: Ptr<ToBoolean>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_to_boolean_logical_not(self, a: Ptr<NodeBase>, b: Ptr<ToBooleanLogicalNot>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_to_name(self, a: Ptr<NodeBase>, b: Ptr<ToName>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_to_number_or_numeric(self, a: Ptr<NodeBase>, b: Ptr<ToNumberOrNumeric>) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_to_object(self, a: Ptr<NodeBase>, b: Ptr<ToObject>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_to_string(self, a: Ptr<NodeBase>, b: Ptr<ToString>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_transition_and_store_array_element(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<TransitionAndStoreArrayElement>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_transition_elements_kind(self, a: Ptr<NodeBase>, b: Ptr<TransitionElementsKind>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_transition_elements_kind_or_check_map(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<TransitionElementsKindOrCheckMap>,
    ) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_trap(self, a: Ptr<NodeBase>, b: Ptr<Trap>) -> bool { a == b.base.base.base.base.base.p() }

    #[inline]
    pub unsafe fn call_truncate_checked_number_as_safe_int_to_int32(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<TruncateCheckedNumberAsSafeIntToInt32>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_truncate_checked_number_or_oddball_to_int32(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<TruncateCheckedNumberOrOddballToInt32>,
    ) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_truncate_float64_as_safe_int_to_int32(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<TruncateFloat64AsSafeIntToInt32>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_truncate_float64_to_int32(self, a: Ptr<NodeBase>, b: Ptr<TruncateFloat64ToInt32>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_truncate_holey_float64_as_safe_int_to_int32(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<TruncateHoleyFloat64AsSafeIntToInt32>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_truncate_holey_float64_to_int32(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<TruncateHoleyFloat64ToInt32>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_truncate_uint32_to_int32(self, a: Ptr<NodeBase>, b: Ptr<TruncateUint32ToInt32>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_truncate_unsafe_number_as_safe_int_to_int32(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<TruncateUnsafeNumberAsSafeIntToInt32>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_truncate_unsafe_number_or_oddball_to_int32(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<TruncateUnsafeNumberOrOddballToInt32>,
    ) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_trusted_constant(self, a: Ptr<NodeBase>, b: Ptr<TrustedConstant>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_turbofan_static_assert(self, a: Ptr<NodeBase>, b: Ptr<TurbofanStaticAssert>) -> bool {
        a == b.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_uint32_constant(self, a: Ptr<NodeBase>, b: Ptr<Uint32Constant>) -> bool { a == b.base.base.p() }

    #[inline]
    pub unsafe fn call_uint32_to_number(self, a: Ptr<NodeBase>, b: Ptr<Uint32ToNumber>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_uint32_to_uint8_clamped(self, a: Ptr<NodeBase>, b: Ptr<Uint32ToUint8Clamped>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_unsafe_float64_to_holey_float64(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<UnsafeFloat64ToHoleyFloat64>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_unsafe_float64_to_int32(self, a: Ptr<NodeBase>, b: Ptr<UnsafeFloat64ToInt32>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_unsafe_holey_float64_to_float64(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<UnsafeHoleyFloat64ToFloat64>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_unsafe_holey_float64_to_int32(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<UnsafeHoleyFloat64ToInt32>,
    ) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_unsafe_int32_to_uint32(self, a: Ptr<NodeBase>, b: Ptr<UnsafeInt32ToUint32>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_unsafe_number_or_oddball_to_float64(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<UnsafeNumberOrOddballToFloat64>,
    ) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_unsafe_number_or_oddball_to_holey_float64(
        self,
        a: Ptr<NodeBase>,
        b: Ptr<UnsafeNumberOrOddballToHoleyFloat64>,
    ) -> bool {
        a == b.base.base.p()
    }

    #[inline]
    pub unsafe fn call_unsafe_number_to_float64(self, a: Ptr<NodeBase>, b: Ptr<UnsafeNumberToFloat64>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_unsafe_smi_tag_float64(self, a: Ptr<NodeBase>, b: Ptr<UnsafeSmiTagFloat64>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_unsafe_smi_tag_holey_float64(self, a: Ptr<NodeBase>, b: Ptr<UnsafeSmiTagHoleyFloat64>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_unsafe_smi_tag_int32(self, a: Ptr<NodeBase>, b: Ptr<UnsafeSmiTagInt32>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_unsafe_smi_tag_int_ptr(self, a: Ptr<NodeBase>, b: Ptr<UnsafeSmiTagIntPtr>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_unsafe_smi_tag_uint32(self, a: Ptr<NodeBase>, b: Ptr<UnsafeSmiTagUint32>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_unsafe_smi_untag(self, a: Ptr<NodeBase>, b: Ptr<UnsafeSmiUntag>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_unwrap_string_wrapper(self, a: Ptr<NodeBase>, b: Ptr<UnwrapStringWrapper>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_update_js_array_length(self, a: Ptr<NodeBase>, b: Ptr<UpdateJSArrayLength>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }

    #[inline]
    pub unsafe fn call_weak_map_prototype_get(self, a: Ptr<NodeBase>, b: Ptr<WeakMapPrototypeGet>) -> bool {
        a == b.base.base.base.base.base.base.p()
    }
}

impl HashEqEq<Ptr<ValueNode>> {
    #[inline]
    pub unsafe fn call_checked_smi_sized_int32(self, a: Ptr<ValueNode>, b: Ptr<CheckedSmiSizedInt32>) -> bool {
        a == b.base.base.base.base.p()
    }
}

impl HashWithSeed_2<HeapObjectHeader, Ptr<HeapObjectHeader>> for HashEqHash<Ptr<HeapObjectHeader>> {
    #[inline(always)]
    unsafe fn hash_with_seed(&self, ptr: Ptr<HeapObjectHeader>, seed: usize) -> usize {
        HashEqHash::<Ptr<HeapObjectHeader>>::hash_with_seed(*self, ptr, seed)
    }
}

#[cfg(feature = "redline")]
impl HashWithSeed_2<Binding, Ptr<Binding>> for HashEqHash<Ptr<Binding>> {
    #[inline(always)]
    unsafe fn hash_with_seed(&self, ptr: Ptr<Binding>, seed: usize) -> usize {
        HashEqHash::<Ptr<Binding>>::hash_with_seed(*self, ptr, seed)
    }
}

#[cfg(feature = "redline")]
impl HashWithSeed_2<Node, Ptr<Node>> for HashEqHash<Ptr<Node>> {
    #[inline(always)]
    unsafe fn hash_with_seed(&self, ptr: Ptr<Node>, seed: usize) -> usize {
        HashEqHash::<Ptr<Node>>::hash_with_seed(*self, ptr, seed)
    }
}

rt::forward!(HashEqHash<Ptr<AstRawString>> as HashWithSeed_2<AstRawString, Ptr<AstRawString>>: hash_with_seed(self, ptr: Ptr<AstRawString>, seed: usize) -> usize = Self::hash_with_seed);
rt::forward!(HashEqHash<Ptr<Instruction>> as HashWithSeed_2<Instruction, Ptr<Instruction>>: hash_with_seed(self, ptr: Ptr<Instruction>, seed: usize) -> usize = Self::hash_with_seed);
rt::forward!(HashEqHash<Ptr<AllocateOp>> as HashWithSeed_2<AllocateOp, Ptr<AllocateOp>>: hash_with_seed(self, ptr: Ptr<AllocateOp>, seed: usize) -> usize = Self::hash_with_seed);
rt::forward!(HashEqHash<Ptr<PackNode>> as HashWithSeed_2<PackNode, Ptr<PackNode>>: hash_with_seed(self, ptr: Ptr<PackNode>, seed: usize) -> usize = Self::hash_with_seed);

impl HashWithSeed_2<BasicBlock, Ptr<BasicBlock>> for HashEqHash<Ptr<BasicBlock>> {
    #[inline(always)]
    unsafe fn hash_with_seed(&self, ptr: Ptr<BasicBlock>, seed: usize) -> usize {
        HashEqHash::<Ptr<BasicBlock>>::hash_with_seed(*self, ptr, seed)
    }
}

impl HashWithSeed_2<NodeBase, Ptr<NodeBase>> for HashEqHash<Ptr<NodeBase>> {
    #[inline(always)]
    unsafe fn hash_with_seed(&self, ptr: Ptr<NodeBase>, seed: usize) -> usize {
        HashEqHash::<Ptr<NodeBase>>::hash_with_seed(*self, ptr, seed)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(HashEqHash<Ptr<DFAState>> as HashWithSeed_2<DFAState, Ptr<DFAState>>: hash_with_seed(self, ptr: Ptr<DFAState>, seed: usize) -> usize = Self::hash_with_seed);
#[cfg(feature = "unittests")]
rt::forward!(HashEqHash<Ptr<Regexp>> as HashWithSeed_2<Regexp, Ptr<Regexp>>: hash_with_seed(self, ptr: Ptr<Regexp>, seed: usize) -> usize = Self::hash_with_seed);
#[cfg(feature = "redline")]
rt::forward!(HashEqHash<Ptr<Scope>> as HashWithSeed_2<Scope, Ptr<Scope>>: hash_with_seed(self, ptr: Ptr<Scope>, seed: usize) -> usize = Self::hash_with_seed);
rt::forward!(HashEqHash<Ptr<Isolate>> as HashWithSeed_2<Isolate, Ptr<Isolate>>: hash_with_seed(self, ptr: Ptr<Isolate>, seed: usize) -> usize = Self::hash_with_seed);
rt::forward!(HashEqHash<Ptr<NormalPage>> as HashWithSeed_2<NormalPage, Ptr<NormalPage>>: hash_with_seed(self, ptr: Ptr<NormalPage>, seed: usize) -> usize = Self::hash_with_seed);
rt::forward!(HashEqHash<Ptr<Block>> as HashWithSeed_2<Block, Ptr<Block>>: hash_with_seed(self, ptr: Ptr<Block>, seed: usize) -> usize = Self::hash_with_seed);
rt::forward!(HashEqHash<Ptr<DeoptFrame>> as HashWithSeed_2<DeoptFrame, Ptr<DeoptFrame>>: hash_with_seed(self, ptr: Ptr<DeoptFrame>, seed: usize) -> usize = Self::hash_with_seed);
rt::forward!(HashEqHash<Ptr<InlinedAllocation>> as HashWithSeed_2<InlinedAllocation, Ptr<InlinedAllocation>>: hash_with_seed(self, ptr: Ptr<InlinedAllocation>, seed: usize) -> usize = Self::hash_with_seed);
rt::forward!(HashEqHash<Ptr<LoadTaggedField>> as HashWithSeed_2<LoadTaggedField, Ptr<LoadTaggedField>>: hash_with_seed(self, ptr: Ptr<LoadTaggedField>, seed: usize) -> usize = Self::hash_with_seed);
rt::forward!(HashEqHash<Ptr<Phi>> as HashWithSeed_2<Phi, Ptr<Phi>>: hash_with_seed(self, ptr: Ptr<Phi>, seed: usize) -> usize = Self::hash_with_seed);
rt::forward!(HashEqHash<Ptr<ValueNode>> as HashWithSeed_2<ValueNode, Ptr<ValueNode>>: hash_with_seed(self, ptr: Ptr<ValueNode>, seed: usize) -> usize = Self::hash_with_seed);
rt::forward!(HashEqHash<Ptr<VirtualObject>> as HashWithSeed_2<VirtualObject, Ptr<VirtualObject>>: hash_with_seed(self, ptr: Ptr<VirtualObject>, seed: usize) -> usize = Self::hash_with_seed);
#[cfg(feature = "redline")]
rt::forward!(HashEqHash<Ptr<Node>> as HashWithSeed_2<Identifier, Ptr<Identifier>>: hash_with_seed(self, ptr: Ptr<Identifier>, seed: usize) -> usize = Self::hash_with_seed_identifier);
rt::forward!(HashEqHash<Ptr<Isolate>> as HashWithSeed_2<Ptr<rt::c_void>, Ptr<rt::c_void>>: hash_with_seed(self, ptr: Ptr<Ptr<rt::c_void>>, seed: usize) -> usize = Self::hash_with_seed_ptrrtcvoid);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Abort, Ptr<Abort>>: hash_with_seed(self, ptr: Ptr<Abort>, seed: usize) -> usize = Self::hash_with_seed_abort);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<AllocateElementsArray, Ptr<AllocateElementsArray>>: hash_with_seed(self, ptr: Ptr<AllocateElementsArray>, seed: usize) -> usize = Self::hash_with_seed_allocate_elements_array);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<AllocationBlock, Ptr<AllocationBlock>>: hash_with_seed(self, ptr: Ptr<AllocationBlock>, seed: usize) -> usize = Self::hash_with_seed_allocation_block);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ArgumentsElements, Ptr<ArgumentsElements>>: hash_with_seed(self, ptr: Ptr<ArgumentsElements>, seed: usize) -> usize = Self::hash_with_seed_arguments_elements);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ArgumentsLength, Ptr<ArgumentsLength>>: hash_with_seed(self, ptr: Ptr<ArgumentsLength>, seed: usize) -> usize = Self::hash_with_seed_arguments_length);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<AssertEscapeAnalysisElided, Ptr<AssertEscapeAnalysisElided>>: hash_with_seed(self, ptr: Ptr<AssertEscapeAnalysisElided>, seed: usize) -> usize = Self::hash_with_seed_assert_escape_analysis_elided);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<AssertInt32, Ptr<AssertInt32>>: hash_with_seed(self, ptr: Ptr<AssertInt32>, seed: usize) -> usize = Self::hash_with_seed_assert_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<AssertPeeled, Ptr<AssertPeeled>>: hash_with_seed(self, ptr: Ptr<AssertPeeled>, seed: usize) -> usize = Self::hash_with_seed_assert_peeled);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<AssertRangeFloat64, Ptr<AssertRangeFloat64>>: hash_with_seed(self, ptr: Ptr<AssertRangeFloat64>, seed: usize) -> usize = Self::hash_with_seed_assert_range_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<AssertRangeInt32, Ptr<AssertRangeInt32>>: hash_with_seed(self, ptr: Ptr<AssertRangeInt32>, seed: usize) -> usize = Self::hash_with_seed_assert_range_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<AssumeMap, Ptr<AssumeMap>>: hash_with_seed(self, ptr: Ptr<AssumeMap>, seed: usize) -> usize = Self::hash_with_seed_assume_map);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<AssumeType, Ptr<AssumeType>>: hash_with_seed(self, ptr: Ptr<AssumeType>, seed: usize) -> usize = Self::hash_with_seed_assume_type);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BigIntBinaryOperation, Ptr<BigIntBinaryOperation>>: hash_with_seed(self, ptr: Ptr<BigIntBinaryOperation>, seed: usize) -> usize = Self::hash_with_seed_bigint_binary_operation);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BigIntCompare, Ptr<BigIntCompare>>: hash_with_seed(self, ptr: Ptr<BigIntCompare>, seed: usize) -> usize = Self::hash_with_seed_bigint_compare);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BigIntNegate, Ptr<BigIntNegate>>: hash_with_seed(self, ptr: Ptr<BigIntNegate>, seed: usize) -> usize = Self::hash_with_seed_bigint_negate);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BranchIfFloat64Compare, Ptr<BranchIfFloat64Compare>>: hash_with_seed(self, ptr: Ptr<BranchIfFloat64Compare>, seed: usize) -> usize = Self::hash_with_seed_branch_if_float64_compare);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BranchIfFloat64IsHole, Ptr<BranchIfFloat64IsHole>>: hash_with_seed(self, ptr: Ptr<BranchIfFloat64IsHole>, seed: usize) -> usize = Self::hash_with_seed_branch_if_float64_is_hole);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BranchIfFloat64IsUndefinedOrHole, Ptr<BranchIfFloat64IsUndefinedOrHole>>: hash_with_seed(self, ptr: Ptr<BranchIfFloat64IsUndefinedOrHole>, seed: usize) -> usize = Self::hash_with_seed_branch_if_float64_is_undefined_or_hole);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BranchIfFloat64ToBooleanTrue, Ptr<BranchIfFloat64ToBooleanTrue>>: hash_with_seed(self, ptr: Ptr<BranchIfFloat64ToBooleanTrue>, seed: usize) -> usize = Self::hash_with_seed_branch_if_float64_to_boolean_true);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BranchIfHoleyFloat64ToBooleanTrue, Ptr<BranchIfHoleyFloat64ToBooleanTrue>>: hash_with_seed(self, ptr: Ptr<BranchIfHoleyFloat64ToBooleanTrue>, seed: usize) -> usize = Self::hash_with_seed_branch_if_holey_float64_to_boolean_true);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BranchIfInt32BitwiseAndNonZero, Ptr<BranchIfInt32BitwiseAndNonZero>>: hash_with_seed(self, ptr: Ptr<BranchIfInt32BitwiseAndNonZero>, seed: usize) -> usize = Self::hash_with_seed_branch_if_int32_bitwise_and_non_zero);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BranchIfInt32Compare, Ptr<BranchIfInt32Compare>>: hash_with_seed(self, ptr: Ptr<BranchIfInt32Compare>, seed: usize) -> usize = Self::hash_with_seed_branch_if_int32_compare);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BranchIfInt32ToBooleanTrue, Ptr<BranchIfInt32ToBooleanTrue>>: hash_with_seed(self, ptr: Ptr<BranchIfInt32ToBooleanTrue>, seed: usize) -> usize = Self::hash_with_seed_branch_if_int32_to_boolean_true);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BranchIfIntPtrToBooleanTrue, Ptr<BranchIfIntPtrToBooleanTrue>>: hash_with_seed(self, ptr: Ptr<BranchIfIntPtrToBooleanTrue>, seed: usize) -> usize = Self::hash_with_seed_branch_if_int_ptr_to_boolean_true);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BranchIfJSReceiver, Ptr<BranchIfJSReceiver>>: hash_with_seed(self, ptr: Ptr<BranchIfJSReceiver>, seed: usize) -> usize = Self::hash_with_seed_branch_if_js_receiver);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BranchIfReferenceEqual, Ptr<BranchIfReferenceEqual>>: hash_with_seed(self, ptr: Ptr<BranchIfReferenceEqual>, seed: usize) -> usize = Self::hash_with_seed_branch_if_reference_equal);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BranchIfRootConstant, Ptr<BranchIfRootConstant>>: hash_with_seed(self, ptr: Ptr<BranchIfRootConstant>, seed: usize) -> usize = Self::hash_with_seed_branch_if_root_constant);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BranchIfSmi, Ptr<BranchIfSmi>>: hash_with_seed(self, ptr: Ptr<BranchIfSmi>, seed: usize) -> usize = Self::hash_with_seed_branch_if_smi);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BranchIfToBooleanTrue, Ptr<BranchIfToBooleanTrue>>: hash_with_seed(self, ptr: Ptr<BranchIfToBooleanTrue>, seed: usize) -> usize = Self::hash_with_seed_branch_if_to_boolean_true);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BranchIfTypedArrayBounds, Ptr<BranchIfTypedArrayBounds>>: hash_with_seed(self, ptr: Ptr<BranchIfTypedArrayBounds>, seed: usize) -> usize = Self::hash_with_seed_branch_if_typed_array_bounds);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BranchIfUint32Compare, Ptr<BranchIfUint32Compare>>: hash_with_seed(self, ptr: Ptr<BranchIfUint32Compare>, seed: usize) -> usize = Self::hash_with_seed_branch_if_uint32_compare);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BranchIfUndefinedOrNull, Ptr<BranchIfUndefinedOrNull>>: hash_with_seed(self, ptr: Ptr<BranchIfUndefinedOrNull>, seed: usize) -> usize = Self::hash_with_seed_branch_if_undefined_or_null);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BranchIfUndetectable, Ptr<BranchIfUndetectable>>: hash_with_seed(self, ptr: Ptr<BranchIfUndetectable>, seed: usize) -> usize = Self::hash_with_seed_branch_if_undetectable);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BuiltinStringFromCharCode, Ptr<BuiltinStringFromCharCode>>: hash_with_seed(self, ptr: Ptr<BuiltinStringFromCharCode>, seed: usize) -> usize = Self::hash_with_seed_builtin_string_from_char_code);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<BuiltinStringPrototypeCharCodeOrCodePointAt, Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>>: hash_with_seed(self, ptr: Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>, seed: usize) -> usize = Self::hash_with_seed_builtin_string_prototype_char_code_or_code_point_at);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Call, Ptr<Call>>: hash_with_seed(self, ptr: Ptr<Call>, seed: usize) -> usize = Self::hash_with_seed_call);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CallBuiltin, Ptr<CallBuiltin>>: hash_with_seed(self, ptr: Ptr<CallBuiltin>, seed: usize) -> usize = Self::hash_with_seed_call_builtin);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CallForwardVarargs, Ptr<CallForwardVarargs>>: hash_with_seed(self, ptr: Ptr<CallForwardVarargs>, seed: usize) -> usize = Self::hash_with_seed_call_forward_varargs);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CallKnownApiFunction, Ptr<CallKnownApiFunction>>: hash_with_seed(self, ptr: Ptr<CallKnownApiFunction>, seed: usize) -> usize = Self::hash_with_seed_call_known_api_function);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CallKnownBuiltin, Ptr<CallKnownBuiltin>>: hash_with_seed(self, ptr: Ptr<CallKnownBuiltin>, seed: usize) -> usize = Self::hash_with_seed_call_known_builtin);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CallKnownJSFunction, Ptr<CallKnownJSFunction>>: hash_with_seed(self, ptr: Ptr<CallKnownJSFunction>, seed: usize) -> usize = Self::hash_with_seed_call_known_js_function);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CallRuntime, Ptr<CallRuntime>>: hash_with_seed(self, ptr: Ptr<CallRuntime>, seed: usize) -> usize = Self::hash_with_seed_call_runtime);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CallSelf, Ptr<CallSelf>>: hash_with_seed(self, ptr: Ptr<CallSelf>, seed: usize) -> usize = Self::hash_with_seed_call_self);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CallWithArrayLike, Ptr<CallWithArrayLike>>: hash_with_seed(self, ptr: Ptr<CallWithArrayLike>, seed: usize) -> usize = Self::hash_with_seed_call_with_array_like);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CallWithSpread, Ptr<CallWithSpread>>: hash_with_seed(self, ptr: Ptr<CallWithSpread>, seed: usize) -> usize = Self::hash_with_seed_call_with_spread);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ChangeFloat64ToHoleyFloat64, Ptr<ChangeFloat64ToHoleyFloat64>>: hash_with_seed(self, ptr: Ptr<ChangeFloat64ToHoleyFloat64>, seed: usize) -> usize = Self::hash_with_seed_change_float64_to_holey_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ChangeInt32ToFloat64, Ptr<ChangeInt32ToFloat64>>: hash_with_seed(self, ptr: Ptr<ChangeInt32ToFloat64>, seed: usize) -> usize = Self::hash_with_seed_change_int32_to_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ChangeInt32ToHoleyFloat64, Ptr<ChangeInt32ToHoleyFloat64>>: hash_with_seed(self, ptr: Ptr<ChangeInt32ToHoleyFloat64>, seed: usize) -> usize = Self::hash_with_seed_change_int32_to_holey_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ChangeIntPtrToFloat64, Ptr<ChangeIntPtrToFloat64>>: hash_with_seed(self, ptr: Ptr<ChangeIntPtrToFloat64>, seed: usize) -> usize = Self::hash_with_seed_change_int_ptr_to_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ChangeUint32ToFloat64, Ptr<ChangeUint32ToFloat64>>: hash_with_seed(self, ptr: Ptr<ChangeUint32ToFloat64>, seed: usize) -> usize = Self::hash_with_seed_change_uint32_to_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ChangeUint32ToHoleyFloat64, Ptr<ChangeUint32ToHoleyFloat64>>: hash_with_seed(self, ptr: Ptr<ChangeUint32ToHoleyFloat64>, seed: usize) -> usize = Self::hash_with_seed_change_uint32_to_holey_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckCacheIndicesNotCleared, Ptr<CheckCacheIndicesNotCleared>>: hash_with_seed(self, ptr: Ptr<CheckCacheIndicesNotCleared>, seed: usize) -> usize = Self::hash_with_seed_check_cache_indices_not_cleared);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckConstructResult, Ptr<CheckConstructResult>>: hash_with_seed(self, ptr: Ptr<CheckConstructResult>, seed: usize) -> usize = Self::hash_with_seed_check_construct_result);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckDerivedConstructResult, Ptr<CheckDerivedConstructResult>>: hash_with_seed(self, ptr: Ptr<CheckDerivedConstructResult>, seed: usize) -> usize = Self::hash_with_seed_check_derived_construct_result);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckDetectableCallable, Ptr<CheckDetectableCallable>>: hash_with_seed(self, ptr: Ptr<CheckDetectableCallable>, seed: usize) -> usize = Self::hash_with_seed_check_detectable_callable);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckDynamicValue, Ptr<CheckDynamicValue>>: hash_with_seed(self, ptr: Ptr<CheckDynamicValue>, seed: usize) -> usize = Self::hash_with_seed_check_dynamic_value);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckFloat64IsSmi, Ptr<CheckFloat64IsSmi>>: hash_with_seed(self, ptr: Ptr<CheckFloat64IsSmi>, seed: usize) -> usize = Self::hash_with_seed_check_float64_is_smi);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckFloat64SameValue, Ptr<CheckFloat64SameValue>>: hash_with_seed(self, ptr: Ptr<CheckFloat64SameValue>, seed: usize) -> usize = Self::hash_with_seed_check_float64_same_value);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckHeapObject, Ptr<CheckHeapObject>>: hash_with_seed(self, ptr: Ptr<CheckHeapObject>, seed: usize) -> usize = Self::hash_with_seed_check_heap_object);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckHoleyFloat64IsSmi, Ptr<CheckHoleyFloat64IsSmi>>: hash_with_seed(self, ptr: Ptr<CheckHoleyFloat64IsSmi>, seed: usize) -> usize = Self::hash_with_seed_check_holey_float64_is_smi);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckHoleyFloat64NotHoleOrUndefined, Ptr<CheckHoleyFloat64NotHoleOrUndefined>>: hash_with_seed(self, ptr: Ptr<CheckHoleyFloat64NotHoleOrUndefined>, seed: usize) -> usize = Self::hash_with_seed_check_holey_float64_not_hole_or_undefined);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckHomomorphicMap, Ptr<CheckHomomorphicMap>>: hash_with_seed(self, ptr: Ptr<CheckHomomorphicMap>, seed: usize) -> usize = Self::hash_with_seed_check_homomorphic_map);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckInstanceType, Ptr<CheckInstanceType>>: hash_with_seed(self, ptr: Ptr<CheckInstanceType>, seed: usize) -> usize = Self::hash_with_seed_check_instance_type);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckInt32Condition, Ptr<CheckInt32Condition>>: hash_with_seed(self, ptr: Ptr<CheckInt32Condition>, seed: usize) -> usize = Self::hash_with_seed_check_int32_condition);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckInt32IsSmi, Ptr<CheckInt32IsSmi>>: hash_with_seed(self, ptr: Ptr<CheckInt32IsSmi>, seed: usize) -> usize = Self::hash_with_seed_check_int32_is_smi);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckIntPtrIsSmi, Ptr<CheckIntPtrIsSmi>>: hash_with_seed(self, ptr: Ptr<CheckIntPtrIsSmi>, seed: usize) -> usize = Self::hash_with_seed_check_int_ptr_is_smi);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckJSDataViewBounds, Ptr<CheckJSDataViewBounds>>: hash_with_seed(self, ptr: Ptr<CheckJSDataViewBounds>, seed: usize) -> usize = Self::hash_with_seed_check_js_data_view_bounds);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckJSReceiverOrNullOrUndefined, Ptr<CheckJSReceiverOrNullOrUndefined>>: hash_with_seed(self, ptr: Ptr<CheckJSReceiverOrNullOrUndefined>, seed: usize) -> usize = Self::hash_with_seed_check_js_receiver_or_null_or_undefined);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckMaglevType, Ptr<CheckMaglevType>>: hash_with_seed(self, ptr: Ptr<CheckMaglevType>, seed: usize) -> usize = Self::hash_with_seed_check_maglev_type);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckMaps, Ptr<CheckMaps>>: hash_with_seed(self, ptr: Ptr<CheckMaps>, seed: usize) -> usize = Self::hash_with_seed_check_maps);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckMapsWithAlreadyLoadedMap, Ptr<CheckMapsWithAlreadyLoadedMap>>: hash_with_seed(self, ptr: Ptr<CheckMapsWithAlreadyLoadedMap>, seed: usize) -> usize = Self::hash_with_seed_check_maps_with_already_loaded_map);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckMapsWithMigration, Ptr<CheckMapsWithMigration>>: hash_with_seed(self, ptr: Ptr<CheckMapsWithMigration>, seed: usize) -> usize = Self::hash_with_seed_check_maps_with_migration);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckMapsWithMigrationAndDeopt, Ptr<CheckMapsWithMigrationAndDeopt>>: hash_with_seed(self, ptr: Ptr<CheckMapsWithMigrationAndDeopt>, seed: usize) -> usize = Self::hash_with_seed_check_maps_with_migration_and_deopt);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckNotHole, Ptr<CheckNotHole>>: hash_with_seed(self, ptr: Ptr<CheckNotHole>, seed: usize) -> usize = Self::hash_with_seed_check_not_hole);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckNotUndefined, Ptr<CheckNotUndefined>>: hash_with_seed(self, ptr: Ptr<CheckNotUndefined>, seed: usize) -> usize = Self::hash_with_seed_check_not_undefined);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckNumber, Ptr<CheckNumber>>: hash_with_seed(self, ptr: Ptr<CheckNumber>, seed: usize) -> usize = Self::hash_with_seed_check_number);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckSmi, Ptr<CheckSmi>>: hash_with_seed(self, ptr: Ptr<CheckSmi>, seed: usize) -> usize = Self::hash_with_seed_check_smi);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckString, Ptr<CheckString>>: hash_with_seed(self, ptr: Ptr<CheckString>, seed: usize) -> usize = Self::hash_with_seed_check_string);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckStringOrOddball, Ptr<CheckStringOrOddball>>: hash_with_seed(self, ptr: Ptr<CheckStringOrOddball>, seed: usize) -> usize = Self::hash_with_seed_check_string_or_oddball);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckStringOrStringWrapper, Ptr<CheckStringOrStringWrapper>>: hash_with_seed(self, ptr: Ptr<CheckStringOrStringWrapper>, seed: usize) -> usize = Self::hash_with_seed_check_string_or_string_wrapper);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckSymbol, Ptr<CheckSymbol>>: hash_with_seed(self, ptr: Ptr<CheckSymbol>, seed: usize) -> usize = Self::hash_with_seed_check_symbol);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckTypedArrayBounds, Ptr<CheckTypedArrayBounds>>: hash_with_seed(self, ptr: Ptr<CheckTypedArrayBounds>, seed: usize) -> usize = Self::hash_with_seed_check_typed_array_bounds);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckTypedArrayValid, Ptr<CheckTypedArrayValid>>: hash_with_seed(self, ptr: Ptr<CheckTypedArrayValid>, seed: usize) -> usize = Self::hash_with_seed_check_typed_array_valid);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckUint32IsSmi, Ptr<CheckUint32IsSmi>>: hash_with_seed(self, ptr: Ptr<CheckUint32IsSmi>, seed: usize) -> usize = Self::hash_with_seed_check_uint32_is_smi);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckValue, Ptr<CheckValue>>: hash_with_seed(self, ptr: Ptr<CheckValue>, seed: usize) -> usize = Self::hash_with_seed_check_value);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckValueEqualsInt32, Ptr<CheckValueEqualsInt32>>: hash_with_seed(self, ptr: Ptr<CheckValueEqualsInt32>, seed: usize) -> usize = Self::hash_with_seed_check_value_equals_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckValueEqualsString, Ptr<CheckValueEqualsString>>: hash_with_seed(self, ptr: Ptr<CheckValueEqualsString>, seed: usize) -> usize = Self::hash_with_seed_check_value_equals_string);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedFloat64ToInt32, Ptr<CheckedFloat64ToInt32>>: hash_with_seed(self, ptr: Ptr<CheckedFloat64ToInt32>, seed: usize) -> usize = Self::hash_with_seed_checked_float64_to_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedFloat64ToSmiSizedInt32, Ptr<CheckedFloat64ToSmiSizedInt32>>: hash_with_seed(self, ptr: Ptr<CheckedFloat64ToSmiSizedInt32>, seed: usize) -> usize = Self::hash_with_seed_checked_float64_to_smi_sized_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedFloat64ToUint32, Ptr<CheckedFloat64ToUint32>>: hash_with_seed(self, ptr: Ptr<CheckedFloat64ToUint32>, seed: usize) -> usize = Self::hash_with_seed_checked_float64_to_uint32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedHoleyFloat64ToFloat64, Ptr<CheckedHoleyFloat64ToFloat64>>: hash_with_seed(self, ptr: Ptr<CheckedHoleyFloat64ToFloat64>, seed: usize) -> usize = Self::hash_with_seed_checked_holey_float64_to_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedHoleyFloat64ToInt32, Ptr<CheckedHoleyFloat64ToInt32>>: hash_with_seed(self, ptr: Ptr<CheckedHoleyFloat64ToInt32>, seed: usize) -> usize = Self::hash_with_seed_checked_holey_float64_to_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedHoleyFloat64ToSmiSizedInt32, Ptr<CheckedHoleyFloat64ToSmiSizedInt32>>: hash_with_seed(self, ptr: Ptr<CheckedHoleyFloat64ToSmiSizedInt32>, seed: usize) -> usize = Self::hash_with_seed_checked_holey_float64_to_smi_sized_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedHoleyFloat64ToUint32, Ptr<CheckedHoleyFloat64ToUint32>>: hash_with_seed(self, ptr: Ptr<CheckedHoleyFloat64ToUint32>, seed: usize) -> usize = Self::hash_with_seed_checked_holey_float64_to_uint32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedInt32ToUint32, Ptr<CheckedInt32ToUint32>>: hash_with_seed(self, ptr: Ptr<CheckedInt32ToUint32>, seed: usize) -> usize = Self::hash_with_seed_checked_int32_to_uint32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedIntPtrToInt32, Ptr<CheckedIntPtrToInt32>>: hash_with_seed(self, ptr: Ptr<CheckedIntPtrToInt32>, seed: usize) -> usize = Self::hash_with_seed_checked_int_ptr_to_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedIntPtrToUint32, Ptr<CheckedIntPtrToUint32>>: hash_with_seed(self, ptr: Ptr<CheckedIntPtrToUint32>, seed: usize) -> usize = Self::hash_with_seed_checked_int_ptr_to_uint32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedInternalizedString, Ptr<CheckedInternalizedString>>: hash_with_seed(self, ptr: Ptr<CheckedInternalizedString>, seed: usize) -> usize = Self::hash_with_seed_checked_internalized_string);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedNumberOrOddballToFloat64, Ptr<CheckedNumberOrOddballToFloat64>>: hash_with_seed(self, ptr: Ptr<CheckedNumberOrOddballToFloat64>, seed: usize) -> usize = Self::hash_with_seed_checked_number_or_oddball_to_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedNumberOrOddballToHoleyFloat64, Ptr<CheckedNumberOrOddballToHoleyFloat64>>: hash_with_seed(self, ptr: Ptr<CheckedNumberOrOddballToHoleyFloat64>, seed: usize) -> usize = Self::hash_with_seed_checked_number_or_oddball_to_holey_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedNumberOrOddballToUint8Clamped, Ptr<CheckedNumberOrOddballToUint8Clamped>>: hash_with_seed(self, ptr: Ptr<CheckedNumberOrOddballToUint8Clamped>, seed: usize) -> usize = Self::hash_with_seed_checked_number_or_oddball_to_uint8_clamped);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedNumberToFloat64, Ptr<CheckedNumberToFloat64>>: hash_with_seed(self, ptr: Ptr<CheckedNumberToFloat64>, seed: usize) -> usize = Self::hash_with_seed_checked_number_to_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedNumberToInt32, Ptr<CheckedNumberToInt32>>: hash_with_seed(self, ptr: Ptr<CheckedNumberToInt32>, seed: usize) -> usize = Self::hash_with_seed_checked_number_to_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedObjectToIndex, Ptr<CheckedObjectToIndex>>: hash_with_seed(self, ptr: Ptr<CheckedObjectToIndex>, seed: usize) -> usize = Self::hash_with_seed_checked_object_to_index);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedSmiDecrement, Ptr<CheckedSmiDecrement>>: hash_with_seed(self, ptr: Ptr<CheckedSmiDecrement>, seed: usize) -> usize = Self::hash_with_seed_checked_smi_decrement);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedSmiIncrement, Ptr<CheckedSmiIncrement>>: hash_with_seed(self, ptr: Ptr<CheckedSmiIncrement>, seed: usize) -> usize = Self::hash_with_seed_checked_smi_increment);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedSmiSizedInt32, Ptr<CheckedSmiSizedInt32>>: hash_with_seed(self, ptr: Ptr<CheckedSmiSizedInt32>, seed: usize) -> usize = Self::hash_with_seed_checked_smi_sized_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedSmiTagFloat64, Ptr<CheckedSmiTagFloat64>>: hash_with_seed(self, ptr: Ptr<CheckedSmiTagFloat64>, seed: usize) -> usize = Self::hash_with_seed_checked_smi_tag_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedSmiTagHoleyFloat64, Ptr<CheckedSmiTagHoleyFloat64>>: hash_with_seed(self, ptr: Ptr<CheckedSmiTagHoleyFloat64>, seed: usize) -> usize = Self::hash_with_seed_checked_smi_tag_holey_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedSmiTagInt32, Ptr<CheckedSmiTagInt32>>: hash_with_seed(self, ptr: Ptr<CheckedSmiTagInt32>, seed: usize) -> usize = Self::hash_with_seed_checked_smi_tag_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedSmiTagIntPtr, Ptr<CheckedSmiTagIntPtr>>: hash_with_seed(self, ptr: Ptr<CheckedSmiTagIntPtr>, seed: usize) -> usize = Self::hash_with_seed_checked_smi_tag_int_ptr);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedSmiTagUint32, Ptr<CheckedSmiTagUint32>>: hash_with_seed(self, ptr: Ptr<CheckedSmiTagUint32>, seed: usize) -> usize = Self::hash_with_seed_checked_smi_tag_uint32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedSmiUntag, Ptr<CheckedSmiUntag>>: hash_with_seed(self, ptr: Ptr<CheckedSmiUntag>, seed: usize) -> usize = Self::hash_with_seed_checked_smi_untag);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckedUint32ToInt32, Ptr<CheckedUint32ToInt32>>: hash_with_seed(self, ptr: Ptr<CheckedUint32ToInt32>, seed: usize) -> usize = Self::hash_with_seed_checked_uint32_to_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CheckpointedJump, Ptr<CheckpointedJump>>: hash_with_seed(self, ptr: Ptr<CheckpointedJump>, seed: usize) -> usize = Self::hash_with_seed_checkpointed_jump);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ConsStringMap, Ptr<ConsStringMap>>: hash_with_seed(self, ptr: Ptr<ConsStringMap>, seed: usize) -> usize = Self::hash_with_seed_cons_string_map);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ConstantGapMove, Ptr<ConstantGapMove>>: hash_with_seed(self, ptr: Ptr<ConstantGapMove>, seed: usize) -> usize = Self::hash_with_seed_constant_gap_move);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Construct, Ptr<Construct>>: hash_with_seed(self, ptr: Ptr<Construct>, seed: usize) -> usize = Self::hash_with_seed_construct);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ConstructForwardVarargs, Ptr<ConstructForwardVarargs>>: hash_with_seed(self, ptr: Ptr<ConstructForwardVarargs>, seed: usize) -> usize = Self::hash_with_seed_construct_forward_varargs);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ConstructWithSpread, Ptr<ConstructWithSpread>>: hash_with_seed(self, ptr: Ptr<ConstructWithSpread>, seed: usize) -> usize = Self::hash_with_seed_construct_with_spread);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ConvertHoleToUndefined, Ptr<ConvertHoleToUndefined>>: hash_with_seed(self, ptr: Ptr<ConvertHoleToUndefined>, seed: usize) -> usize = Self::hash_with_seed_convert_hole_to_undefined);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ConvertReceiver, Ptr<ConvertReceiver>>: hash_with_seed(self, ptr: Ptr<ConvertReceiver>, seed: usize) -> usize = Self::hash_with_seed_convert_receiver);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CreateArrayLiteral, Ptr<CreateArrayLiteral>>: hash_with_seed(self, ptr: Ptr<CreateArrayLiteral>, seed: usize) -> usize = Self::hash_with_seed_create_array_literal);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CreateClosure, Ptr<CreateClosure>>: hash_with_seed(self, ptr: Ptr<CreateClosure>, seed: usize) -> usize = Self::hash_with_seed_create_closure);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CreateFastArrayElements, Ptr<CreateFastArrayElements>>: hash_with_seed(self, ptr: Ptr<CreateFastArrayElements>, seed: usize) -> usize = Self::hash_with_seed_create_fast_array_elements);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CreateFunctionContext, Ptr<CreateFunctionContext>>: hash_with_seed(self, ptr: Ptr<CreateFunctionContext>, seed: usize) -> usize = Self::hash_with_seed_create_function_context);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CreateObjectLiteral, Ptr<CreateObjectLiteral>>: hash_with_seed(self, ptr: Ptr<CreateObjectLiteral>, seed: usize) -> usize = Self::hash_with_seed_create_object_literal);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CreateRegExpLiteral, Ptr<CreateRegExpLiteral>>: hash_with_seed(self, ptr: Ptr<CreateRegExpLiteral>, seed: usize) -> usize = Self::hash_with_seed_create_regexp_literal);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CreateShallowArrayLiteral, Ptr<CreateShallowArrayLiteral>>: hash_with_seed(self, ptr: Ptr<CreateShallowArrayLiteral>, seed: usize) -> usize = Self::hash_with_seed_create_shallow_array_literal);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<CreateShallowObjectLiteral, Ptr<CreateShallowObjectLiteral>>: hash_with_seed(self, ptr: Ptr<CreateShallowObjectLiteral>, seed: usize) -> usize = Self::hash_with_seed_create_shallow_object_literal);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Dead, Ptr<Dead>>: hash_with_seed(self, ptr: Ptr<Dead>, seed: usize) -> usize = Self::hash_with_seed_dead);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<DeadValue, Ptr<DeadValue>>: hash_with_seed(self, ptr: Ptr<DeadValue>, seed: usize) -> usize = Self::hash_with_seed_dead_value);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<DebugBreak, Ptr<DebugBreak>>: hash_with_seed(self, ptr: Ptr<DebugBreak>, seed: usize) -> usize = Self::hash_with_seed_debug_break);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<DefineKeyedOwnGeneric, Ptr<DefineKeyedOwnGeneric>>: hash_with_seed(self, ptr: Ptr<DefineKeyedOwnGeneric>, seed: usize) -> usize = Self::hash_with_seed_define_keyed_own_generic);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<DefineNamedOwnGeneric, Ptr<DefineNamedOwnGeneric>>: hash_with_seed(self, ptr: Ptr<DefineNamedOwnGeneric>, seed: usize) -> usize = Self::hash_with_seed_define_named_own_generic);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<DeleteProperty, Ptr<DeleteProperty>>: hash_with_seed(self, ptr: Ptr<DeleteProperty>, seed: usize) -> usize = Self::hash_with_seed_delete_property);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Deopt, Ptr<Deopt>>: hash_with_seed(self, ptr: Ptr<Deopt>, seed: usize) -> usize = Self::hash_with_seed_deopt);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<EnsureWritableFastElements, Ptr<EnsureWritableFastElements>>: hash_with_seed(self, ptr: Ptr<EnsureWritableFastElements>, seed: usize) -> usize = Self::hash_with_seed_ensure_writable_fast_elements);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ExtendPropertiesBackingStore, Ptr<ExtendPropertiesBackingStore>>: hash_with_seed(self, ptr: Ptr<ExtendPropertiesBackingStore>, seed: usize) -> usize = Self::hash_with_seed_extend_properties_backing_store);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<FastCreateClosure, Ptr<FastCreateClosure>>: hash_with_seed(self, ptr: Ptr<FastCreateClosure>, seed: usize) -> usize = Self::hash_with_seed_fast_create_closure);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64Abs, Ptr<Float64Abs>>: hash_with_seed(self, ptr: Ptr<Float64Abs>, seed: usize) -> usize = Self::hash_with_seed_float64_abs);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64Add, Ptr<Float64Add>>: hash_with_seed(self, ptr: Ptr<Float64Add>, seed: usize) -> usize = Self::hash_with_seed_float64_add);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64Compare, Ptr<Float64Compare>>: hash_with_seed(self, ptr: Ptr<Float64Compare>, seed: usize) -> usize = Self::hash_with_seed_float64_compare);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64Constant, Ptr<Float64Constant>>: hash_with_seed(self, ptr: Ptr<Float64Constant>, seed: usize) -> usize = Self::hash_with_seed_float64_constant);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64CountLeadingZeros, Ptr<Float64CountLeadingZeros>>: hash_with_seed(self, ptr: Ptr<Float64CountLeadingZeros>, seed: usize) -> usize = Self::hash_with_seed_float64_count_leading_zeros);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64Divide, Ptr<Float64Divide>>: hash_with_seed(self, ptr: Ptr<Float64Divide>, seed: usize) -> usize = Self::hash_with_seed_float64_divide);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64Exponentiate, Ptr<Float64Exponentiate>>: hash_with_seed(self, ptr: Ptr<Float64Exponentiate>, seed: usize) -> usize = Self::hash_with_seed_float64_exponentiate);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64Ieee754Binary, Ptr<Float64Ieee754Binary>>: hash_with_seed(self, ptr: Ptr<Float64Ieee754Binary>, seed: usize) -> usize = Self::hash_with_seed_float64_ieee754_binary);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64Ieee754Unary, Ptr<Float64Ieee754Unary>>: hash_with_seed(self, ptr: Ptr<Float64Ieee754Unary>, seed: usize) -> usize = Self::hash_with_seed_float64_ieee754_unary);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64Max, Ptr<Float64Max>>: hash_with_seed(self, ptr: Ptr<Float64Max>, seed: usize) -> usize = Self::hash_with_seed_float64_max);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64Min, Ptr<Float64Min>>: hash_with_seed(self, ptr: Ptr<Float64Min>, seed: usize) -> usize = Self::hash_with_seed_float64_min);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64Modulus, Ptr<Float64Modulus>>: hash_with_seed(self, ptr: Ptr<Float64Modulus>, seed: usize) -> usize = Self::hash_with_seed_float64_modulus);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64Multiply, Ptr<Float64Multiply>>: hash_with_seed(self, ptr: Ptr<Float64Multiply>, seed: usize) -> usize = Self::hash_with_seed_float64_multiply);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64Negate, Ptr<Float64Negate>>: hash_with_seed(self, ptr: Ptr<Float64Negate>, seed: usize) -> usize = Self::hash_with_seed_float64_negate);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64Round, Ptr<Float64Round>>: hash_with_seed(self, ptr: Ptr<Float64Round>, seed: usize) -> usize = Self::hash_with_seed_float64_round);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64RoundToFloat32, Ptr<Float64RoundToFloat32>>: hash_with_seed(self, ptr: Ptr<Float64RoundToFloat32>, seed: usize) -> usize = Self::hash_with_seed_float64_round_to_float32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64SameValue, Ptr<Float64SameValue>>: hash_with_seed(self, ptr: Ptr<Float64SameValue>, seed: usize) -> usize = Self::hash_with_seed_float64_same_value);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64SpeculateSafeAdd, Ptr<Float64SpeculateSafeAdd>>: hash_with_seed(self, ptr: Ptr<Float64SpeculateSafeAdd>, seed: usize) -> usize = Self::hash_with_seed_float64_speculate_safe_add);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64Sqrt, Ptr<Float64Sqrt>>: hash_with_seed(self, ptr: Ptr<Float64Sqrt>, seed: usize) -> usize = Self::hash_with_seed_float64_sqrt);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64Subtract, Ptr<Float64Subtract>>: hash_with_seed(self, ptr: Ptr<Float64Subtract>, seed: usize) -> usize = Self::hash_with_seed_float64_subtract);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64ToBoolean, Ptr<Float64ToBoolean>>: hash_with_seed(self, ptr: Ptr<Float64ToBoolean>, seed: usize) -> usize = Self::hash_with_seed_float64_to_boolean);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64ToSilencedFloat64, Ptr<Float64ToSilencedFloat64>>: hash_with_seed(self, ptr: Ptr<Float64ToSilencedFloat64>, seed: usize) -> usize = Self::hash_with_seed_float64_to_silenced_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64ToString, Ptr<Float64ToString>>: hash_with_seed(self, ptr: Ptr<Float64ToString>, seed: usize) -> usize = Self::hash_with_seed_float64_to_string);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64ToTagged, Ptr<Float64ToTagged>>: hash_with_seed(self, ptr: Ptr<Float64ToTagged>, seed: usize) -> usize = Self::hash_with_seed_float64_to_tagged);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Float64ToUint8Clamped, Ptr<Float64ToUint8Clamped>>: hash_with_seed(self, ptr: Ptr<Float64ToUint8Clamped>, seed: usize) -> usize = Self::hash_with_seed_float64_to_uint8_clamped);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ForInNext, Ptr<ForInNext>>: hash_with_seed(self, ptr: Ptr<ForInNext>, seed: usize) -> usize = Self::hash_with_seed_for_in_next);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ForInPrepare, Ptr<ForInPrepare>>: hash_with_seed(self, ptr: Ptr<ForInPrepare>, seed: usize) -> usize = Self::hash_with_seed_for_in_prepare);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<FulfillPromise, Ptr<FulfillPromise>>: hash_with_seed(self, ptr: Ptr<FulfillPromise>, seed: usize) -> usize = Self::hash_with_seed_fulfill_promise);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<FunctionEntryStackCheck, Ptr<FunctionEntryStackCheck>>: hash_with_seed(self, ptr: Ptr<FunctionEntryStackCheck>, seed: usize) -> usize = Self::hash_with_seed_function_entry_stack_check);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GapMove, Ptr<GapMove>>: hash_with_seed(self, ptr: Ptr<GapMove>, seed: usize) -> usize = Self::hash_with_seed_gap_move);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GeneratorRestoreRegister, Ptr<GeneratorRestoreRegister>>: hash_with_seed(self, ptr: Ptr<GeneratorRestoreRegister>, seed: usize) -> usize = Self::hash_with_seed_generator_restore_register);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GeneratorStore, Ptr<GeneratorStore>>: hash_with_seed(self, ptr: Ptr<GeneratorStore>, seed: usize) -> usize = Self::hash_with_seed_generator_store);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericAdd, Ptr<GenericAdd>>: hash_with_seed(self, ptr: Ptr<GenericAdd>, seed: usize) -> usize = Self::hash_with_seed_generic_add);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericBitwiseAnd, Ptr<GenericBitwiseAnd>>: hash_with_seed(self, ptr: Ptr<GenericBitwiseAnd>, seed: usize) -> usize = Self::hash_with_seed_generic_bitwise_and);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericBitwiseNot, Ptr<GenericBitwiseNot>>: hash_with_seed(self, ptr: Ptr<GenericBitwiseNot>, seed: usize) -> usize = Self::hash_with_seed_generic_bitwise_not);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericBitwiseOr, Ptr<GenericBitwiseOr>>: hash_with_seed(self, ptr: Ptr<GenericBitwiseOr>, seed: usize) -> usize = Self::hash_with_seed_generic_bitwise_or);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericBitwiseXor, Ptr<GenericBitwiseXor>>: hash_with_seed(self, ptr: Ptr<GenericBitwiseXor>, seed: usize) -> usize = Self::hash_with_seed_generic_bitwise_xor);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericDecrement, Ptr<GenericDecrement>>: hash_with_seed(self, ptr: Ptr<GenericDecrement>, seed: usize) -> usize = Self::hash_with_seed_generic_decrement);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericDivide, Ptr<GenericDivide>>: hash_with_seed(self, ptr: Ptr<GenericDivide>, seed: usize) -> usize = Self::hash_with_seed_generic_divide);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericEqual, Ptr<GenericEqual>>: hash_with_seed(self, ptr: Ptr<GenericEqual>, seed: usize) -> usize = Self::hash_with_seed_generic_equal);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericExponentiate, Ptr<GenericExponentiate>>: hash_with_seed(self, ptr: Ptr<GenericExponentiate>, seed: usize) -> usize = Self::hash_with_seed_generic_exponentiate);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericGreaterThan, Ptr<GenericGreaterThan>>: hash_with_seed(self, ptr: Ptr<GenericGreaterThan>, seed: usize) -> usize = Self::hash_with_seed_generic_greater_than);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericGreaterThanOrEqual, Ptr<GenericGreaterThanOrEqual>>: hash_with_seed(self, ptr: Ptr<GenericGreaterThanOrEqual>, seed: usize) -> usize = Self::hash_with_seed_generic_greater_than_or_equal);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericIncrement, Ptr<GenericIncrement>>: hash_with_seed(self, ptr: Ptr<GenericIncrement>, seed: usize) -> usize = Self::hash_with_seed_generic_increment);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericLessThan, Ptr<GenericLessThan>>: hash_with_seed(self, ptr: Ptr<GenericLessThan>, seed: usize) -> usize = Self::hash_with_seed_generic_less_than);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericLessThanOrEqual, Ptr<GenericLessThanOrEqual>>: hash_with_seed(self, ptr: Ptr<GenericLessThanOrEqual>, seed: usize) -> usize = Self::hash_with_seed_generic_less_than_or_equal);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericModulus, Ptr<GenericModulus>>: hash_with_seed(self, ptr: Ptr<GenericModulus>, seed: usize) -> usize = Self::hash_with_seed_generic_modulus);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericMultiply, Ptr<GenericMultiply>>: hash_with_seed(self, ptr: Ptr<GenericMultiply>, seed: usize) -> usize = Self::hash_with_seed_generic_multiply);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericNegate, Ptr<GenericNegate>>: hash_with_seed(self, ptr: Ptr<GenericNegate>, seed: usize) -> usize = Self::hash_with_seed_generic_negate);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericShiftLeft, Ptr<GenericShiftLeft>>: hash_with_seed(self, ptr: Ptr<GenericShiftLeft>, seed: usize) -> usize = Self::hash_with_seed_generic_shift_left);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericShiftRight, Ptr<GenericShiftRight>>: hash_with_seed(self, ptr: Ptr<GenericShiftRight>, seed: usize) -> usize = Self::hash_with_seed_generic_shift_right);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericShiftRightLogical, Ptr<GenericShiftRightLogical>>: hash_with_seed(self, ptr: Ptr<GenericShiftRightLogical>, seed: usize) -> usize = Self::hash_with_seed_generic_shift_right_logical);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericStrictEqual, Ptr<GenericStrictEqual>>: hash_with_seed(self, ptr: Ptr<GenericStrictEqual>, seed: usize) -> usize = Self::hash_with_seed_generic_strict_equal);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GenericSubtract, Ptr<GenericSubtract>>: hash_with_seed(self, ptr: Ptr<GenericSubtract>, seed: usize) -> usize = Self::hash_with_seed_generic_subtract);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GetContinuationPreservedEmbedderData, Ptr<GetContinuationPreservedEmbedderData>>: hash_with_seed(self, ptr: Ptr<GetContinuationPreservedEmbedderData>, seed: usize) -> usize = Self::hash_with_seed_get_continuation_preserved_embedder_data);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GetIterator, Ptr<GetIterator>>: hash_with_seed(self, ptr: Ptr<GetIterator>, seed: usize) -> usize = Self::hash_with_seed_get_iterator);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GetKeyedGeneric, Ptr<GetKeyedGeneric>>: hash_with_seed(self, ptr: Ptr<GetKeyedGeneric>, seed: usize) -> usize = Self::hash_with_seed_get_keyed_generic);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GetSecondReturnedValue, Ptr<GetSecondReturnedValue>>: hash_with_seed(self, ptr: Ptr<GetSecondReturnedValue>, seed: usize) -> usize = Self::hash_with_seed_get_second_returned_value);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<GetTemplateObject, Ptr<GetTemplateObject>>: hash_with_seed(self, ptr: Ptr<GetTemplateObject>, seed: usize) -> usize = Self::hash_with_seed_get_template_object);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<HandleNoHeapWritesInterrupt, Ptr<HandleNoHeapWritesInterrupt>>: hash_with_seed(self, ptr: Ptr<HandleNoHeapWritesInterrupt>, seed: usize) -> usize = Self::hash_with_seed_handle_no_heap_writes_interrupt);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<HasInPrototypeChain, Ptr<HasInPrototypeChain>>: hash_with_seed(self, ptr: Ptr<HasInPrototypeChain>, seed: usize) -> usize = Self::hash_with_seed_has_in_prototype_chain);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<HeapConstant, Ptr<HeapConstant>>: hash_with_seed(self, ptr: Ptr<HeapConstant>, seed: usize) -> usize = Self::hash_with_seed_heap_constant);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<HoleyFloat64Constant, Ptr<HoleyFloat64Constant>>: hash_with_seed(self, ptr: Ptr<HoleyFloat64Constant>, seed: usize) -> usize = Self::hash_with_seed_holey_float64_constant);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<HoleyFloat64IsUndefinedOrHole, Ptr<HoleyFloat64IsUndefinedOrHole>>: hash_with_seed(self, ptr: Ptr<HoleyFloat64IsUndefinedOrHole>, seed: usize) -> usize = Self::hash_with_seed_holey_float64_is_undefined_or_hole);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<HoleyFloat64ToTagged, Ptr<HoleyFloat64ToTagged>>: hash_with_seed(self, ptr: Ptr<HoleyFloat64ToTagged>, seed: usize) -> usize = Self::hash_with_seed_holey_float64_to_tagged);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Identity, Ptr<Identity>>: hash_with_seed(self, ptr: Ptr<Identity>, seed: usize) -> usize = Self::hash_with_seed_identity);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<InitialValue, Ptr<InitialValue>>: hash_with_seed(self, ptr: Ptr<InitialValue>, seed: usize) -> usize = Self::hash_with_seed_initial_value);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<InlinedAllocation, Ptr<InlinedAllocation>>: hash_with_seed(self, ptr: Ptr<InlinedAllocation>, seed: usize) -> usize = Self::hash_with_seed_inlined_allocation);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32AbsWithOverflow, Ptr<Int32AbsWithOverflow>>: hash_with_seed(self, ptr: Ptr<Int32AbsWithOverflow>, seed: usize) -> usize = Self::hash_with_seed_int32_abs_with_overflow);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32Add, Ptr<Int32Add>>: hash_with_seed(self, ptr: Ptr<Int32Add>, seed: usize) -> usize = Self::hash_with_seed_int32_add);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32AddWithOverflow, Ptr<Int32AddWithOverflow>>: hash_with_seed(self, ptr: Ptr<Int32AddWithOverflow>, seed: usize) -> usize = Self::hash_with_seed_int32_add_with_overflow);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32BitwiseAnd, Ptr<Int32BitwiseAnd>>: hash_with_seed(self, ptr: Ptr<Int32BitwiseAnd>, seed: usize) -> usize = Self::hash_with_seed_int32_bitwise_and);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32BitwiseNot, Ptr<Int32BitwiseNot>>: hash_with_seed(self, ptr: Ptr<Int32BitwiseNot>, seed: usize) -> usize = Self::hash_with_seed_int32_bitwise_not);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32BitwiseOr, Ptr<Int32BitwiseOr>>: hash_with_seed(self, ptr: Ptr<Int32BitwiseOr>, seed: usize) -> usize = Self::hash_with_seed_int32_bitwise_or);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32BitwiseXor, Ptr<Int32BitwiseXor>>: hash_with_seed(self, ptr: Ptr<Int32BitwiseXor>, seed: usize) -> usize = Self::hash_with_seed_int32_bitwise_xor);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32Compare, Ptr<Int32Compare>>: hash_with_seed(self, ptr: Ptr<Int32Compare>, seed: usize) -> usize = Self::hash_with_seed_int32_compare);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32Constant, Ptr<Int32Constant>>: hash_with_seed(self, ptr: Ptr<Int32Constant>, seed: usize) -> usize = Self::hash_with_seed_int32_constant);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32CountLeadingZeros, Ptr<Int32CountLeadingZeros>>: hash_with_seed(self, ptr: Ptr<Int32CountLeadingZeros>, seed: usize) -> usize = Self::hash_with_seed_int32_count_leading_zeros);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32Decrement, Ptr<Int32Decrement>>: hash_with_seed(self, ptr: Ptr<Int32Decrement>, seed: usize) -> usize = Self::hash_with_seed_int32_decrement);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32DecrementWithOverflow, Ptr<Int32DecrementWithOverflow>>: hash_with_seed(self, ptr: Ptr<Int32DecrementWithOverflow>, seed: usize) -> usize = Self::hash_with_seed_int32_decrement_with_overflow);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32Divide, Ptr<Int32Divide>>: hash_with_seed(self, ptr: Ptr<Int32Divide>, seed: usize) -> usize = Self::hash_with_seed_int32_divide);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32DivideWithOverflow, Ptr<Int32DivideWithOverflow>>: hash_with_seed(self, ptr: Ptr<Int32DivideWithOverflow>, seed: usize) -> usize = Self::hash_with_seed_int32_divide_with_overflow);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32Increment, Ptr<Int32Increment>>: hash_with_seed(self, ptr: Ptr<Int32Increment>, seed: usize) -> usize = Self::hash_with_seed_int32_increment);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32IncrementWithOverflow, Ptr<Int32IncrementWithOverflow>>: hash_with_seed(self, ptr: Ptr<Int32IncrementWithOverflow>, seed: usize) -> usize = Self::hash_with_seed_int32_increment_with_overflow);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32ModulusWithOverflow, Ptr<Int32ModulusWithOverflow>>: hash_with_seed(self, ptr: Ptr<Int32ModulusWithOverflow>, seed: usize) -> usize = Self::hash_with_seed_int32_modulus_with_overflow);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32Multiply, Ptr<Int32Multiply>>: hash_with_seed(self, ptr: Ptr<Int32Multiply>, seed: usize) -> usize = Self::hash_with_seed_int32_multiply);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32MultiplyOverflownBits, Ptr<Int32MultiplyOverflownBits>>: hash_with_seed(self, ptr: Ptr<Int32MultiplyOverflownBits>, seed: usize) -> usize = Self::hash_with_seed_int32_multiply_overflown_bits);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32MultiplyWithOverflow, Ptr<Int32MultiplyWithOverflow>>: hash_with_seed(self, ptr: Ptr<Int32MultiplyWithOverflow>, seed: usize) -> usize = Self::hash_with_seed_int32_multiply_with_overflow);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32NegateWithOverflow, Ptr<Int32NegateWithOverflow>>: hash_with_seed(self, ptr: Ptr<Int32NegateWithOverflow>, seed: usize) -> usize = Self::hash_with_seed_int32_negate_with_overflow);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32ShiftLeft, Ptr<Int32ShiftLeft>>: hash_with_seed(self, ptr: Ptr<Int32ShiftLeft>, seed: usize) -> usize = Self::hash_with_seed_int32_shift_left);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32ShiftRight, Ptr<Int32ShiftRight>>: hash_with_seed(self, ptr: Ptr<Int32ShiftRight>, seed: usize) -> usize = Self::hash_with_seed_int32_shift_right);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32ShiftRightLogical, Ptr<Int32ShiftRightLogical>>: hash_with_seed(self, ptr: Ptr<Int32ShiftRightLogical>, seed: usize) -> usize = Self::hash_with_seed_int32_shift_right_logical);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32Subtract, Ptr<Int32Subtract>>: hash_with_seed(self, ptr: Ptr<Int32Subtract>, seed: usize) -> usize = Self::hash_with_seed_int32_subtract);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32SubtractWithOverflow, Ptr<Int32SubtractWithOverflow>>: hash_with_seed(self, ptr: Ptr<Int32SubtractWithOverflow>, seed: usize) -> usize = Self::hash_with_seed_int32_subtract_with_overflow);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32ToBoolean, Ptr<Int32ToBoolean>>: hash_with_seed(self, ptr: Ptr<Int32ToBoolean>, seed: usize) -> usize = Self::hash_with_seed_int32_to_boolean);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32ToNumber, Ptr<Int32ToNumber>>: hash_with_seed(self, ptr: Ptr<Int32ToNumber>, seed: usize) -> usize = Self::hash_with_seed_int32_to_number);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32ToString, Ptr<Int32ToString>>: hash_with_seed(self, ptr: Ptr<Int32ToString>, seed: usize) -> usize = Self::hash_with_seed_int32_to_string);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Int32ToUint8Clamped, Ptr<Int32ToUint8Clamped>>: hash_with_seed(self, ptr: Ptr<Int32ToUint8Clamped>, seed: usize) -> usize = Self::hash_with_seed_int32_to_uint8_clamped);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<IntPtrConstant, Ptr<IntPtrConstant>>: hash_with_seed(self, ptr: Ptr<IntPtrConstant>, seed: usize) -> usize = Self::hash_with_seed_int_ptr_constant);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<IntPtrToBoolean, Ptr<IntPtrToBoolean>>: hash_with_seed(self, ptr: Ptr<IntPtrToBoolean>, seed: usize) -> usize = Self::hash_with_seed_int_ptr_to_boolean);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<IntPtrToNumber, Ptr<IntPtrToNumber>>: hash_with_seed(self, ptr: Ptr<IntPtrToNumber>, seed: usize) -> usize = Self::hash_with_seed_int_ptr_to_number);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Jump, Ptr<Jump>>: hash_with_seed(self, ptr: Ptr<Jump>, seed: usize) -> usize = Self::hash_with_seed_jump);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<JumpLoop, Ptr<JumpLoop>>: hash_with_seed(self, ptr: Ptr<JumpLoop>, seed: usize) -> usize = Self::hash_with_seed_jump_loop);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadContextSlot, Ptr<LoadContextSlot>>: hash_with_seed(self, ptr: Ptr<LoadContextSlot>, seed: usize) -> usize = Self::hash_with_seed_load_context_slot);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadContextSlotNoCells, Ptr<LoadContextSlotNoCells>>: hash_with_seed(self, ptr: Ptr<LoadContextSlotNoCells>, seed: usize) -> usize = Self::hash_with_seed_load_context_slot_no_cells);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadDataViewByteLength, Ptr<LoadDataViewByteLength>>: hash_with_seed(self, ptr: Ptr<LoadDataViewByteLength>, seed: usize) -> usize = Self::hash_with_seed_load_data_view_byte_length);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadDataViewDataPointer, Ptr<LoadDataViewDataPointer>>: hash_with_seed(self, ptr: Ptr<LoadDataViewDataPointer>, seed: usize) -> usize = Self::hash_with_seed_load_data_view_data_pointer);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadDictionaryField, Ptr<LoadDictionaryField>>: hash_with_seed(self, ptr: Ptr<LoadDictionaryField>, seed: usize) -> usize = Self::hash_with_seed_load_dictionary_field);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadDoubleConstantTypedArrayElement, Ptr<LoadDoubleConstantTypedArrayElement>>: hash_with_seed(self, ptr: Ptr<LoadDoubleConstantTypedArrayElement>, seed: usize) -> usize = Self::hash_with_seed_load_double_constant_typed_array_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadDoubleDataViewElement, Ptr<LoadDoubleDataViewElement>>: hash_with_seed(self, ptr: Ptr<LoadDoubleDataViewElement>, seed: usize) -> usize = Self::hash_with_seed_load_double_data_view_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadDoubleTypedArrayElement, Ptr<LoadDoubleTypedArrayElement>>: hash_with_seed(self, ptr: Ptr<LoadDoubleTypedArrayElement>, seed: usize) -> usize = Self::hash_with_seed_load_double_typed_array_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadEnumCacheLength, Ptr<LoadEnumCacheLength>>: hash_with_seed(self, ptr: Ptr<LoadEnumCacheLength>, seed: usize) -> usize = Self::hash_with_seed_load_enum_cache_length);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadFixedArrayElement, Ptr<LoadFixedArrayElement>>: hash_with_seed(self, ptr: Ptr<LoadFixedArrayElement>, seed: usize) -> usize = Self::hash_with_seed_load_fixed_array_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadFixedDoubleArrayElement, Ptr<LoadFixedDoubleArrayElement>>: hash_with_seed(self, ptr: Ptr<LoadFixedDoubleArrayElement>, seed: usize) -> usize = Self::hash_with_seed_load_fixed_double_array_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadFloat64, Ptr<LoadFloat64>>: hash_with_seed(self, ptr: Ptr<LoadFloat64>, seed: usize) -> usize = Self::hash_with_seed_load_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadGlobal, Ptr<LoadGlobal>>: hash_with_seed(self, ptr: Ptr<LoadGlobal>, seed: usize) -> usize = Self::hash_with_seed_load_global);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadHoleyFixedDoubleArrayElement, Ptr<LoadHoleyFixedDoubleArrayElement>>: hash_with_seed(self, ptr: Ptr<LoadHoleyFixedDoubleArrayElement>, seed: usize) -> usize = Self::hash_with_seed_load_holey_fixed_double_array_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadInt32, Ptr<LoadInt32>>: hash_with_seed(self, ptr: Ptr<LoadInt32>, seed: usize) -> usize = Self::hash_with_seed_load_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadInt32DataViewElement, Ptr<LoadInt32DataViewElement>>: hash_with_seed(self, ptr: Ptr<LoadInt32DataViewElement>, seed: usize) -> usize = Self::hash_with_seed_load_int32_data_view_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadNamedFromSuperGeneric, Ptr<LoadNamedFromSuperGeneric>>: hash_with_seed(self, ptr: Ptr<LoadNamedFromSuperGeneric>, seed: usize) -> usize = Self::hash_with_seed_load_named_from_super_generic);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadNamedGeneric, Ptr<LoadNamedGeneric>>: hash_with_seed(self, ptr: Ptr<LoadNamedGeneric>, seed: usize) -> usize = Self::hash_with_seed_load_named_generic);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadSignedIntConstantTypedArrayElement, Ptr<LoadSignedIntConstantTypedArrayElement>>: hash_with_seed(self, ptr: Ptr<LoadSignedIntConstantTypedArrayElement>, seed: usize) -> usize = Self::hash_with_seed_load_signed_int_constant_typed_array_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadSignedIntTypedArrayElement, Ptr<LoadSignedIntTypedArrayElement>>: hash_with_seed(self, ptr: Ptr<LoadSignedIntTypedArrayElement>, seed: usize) -> usize = Self::hash_with_seed_load_signed_int_typed_array_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadTaggedField, Ptr<LoadTaggedField>>: hash_with_seed(self, ptr: Ptr<LoadTaggedField>, seed: usize) -> usize = Self::hash_with_seed_load_tagged_field);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadTaggedFieldByFieldIndex, Ptr<LoadTaggedFieldByFieldIndex>>: hash_with_seed(self, ptr: Ptr<LoadTaggedFieldByFieldIndex>, seed: usize) -> usize = Self::hash_with_seed_load_tagged_field_by_field_index);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadTypedArrayLength, Ptr<LoadTypedArrayLength>>: hash_with_seed(self, ptr: Ptr<LoadTypedArrayLength>, seed: usize) -> usize = Self::hash_with_seed_load_typed_array_length);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadUint32DataViewElement, Ptr<LoadUint32DataViewElement>>: hash_with_seed(self, ptr: Ptr<LoadUint32DataViewElement>, seed: usize) -> usize = Self::hash_with_seed_load_uint32_data_view_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadUnsignedIntConstantTypedArrayElement, Ptr<LoadUnsignedIntConstantTypedArrayElement>>: hash_with_seed(self, ptr: Ptr<LoadUnsignedIntConstantTypedArrayElement>, seed: usize) -> usize = Self::hash_with_seed_load_unsigned_int_constant_typed_array_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LoadUnsignedIntTypedArrayElement, Ptr<LoadUnsignedIntTypedArrayElement>>: hash_with_seed(self, ptr: Ptr<LoadUnsignedIntTypedArrayElement>, seed: usize) -> usize = Self::hash_with_seed_load_unsigned_int_typed_array_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<LogicalNot, Ptr<LogicalNot>>: hash_with_seed(self, ptr: Ptr<LogicalNot>, seed: usize) -> usize = Self::hash_with_seed_logical_not);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<MajorGCForCompilerTesting, Ptr<MajorGCForCompilerTesting>>: hash_with_seed(self, ptr: Ptr<MajorGCForCompilerTesting>, seed: usize) -> usize = Self::hash_with_seed_major_gc_for_compiler_testing);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<MapPrototypeGet, Ptr<MapPrototypeGet>>: hash_with_seed(self, ptr: Ptr<MapPrototypeGet>, seed: usize) -> usize = Self::hash_with_seed_map_prototype_get);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<MapPrototypeGetInt32Key, Ptr<MapPrototypeGetInt32Key>>: hash_with_seed(self, ptr: Ptr<MapPrototypeGetInt32Key>, seed: usize) -> usize = Self::hash_with_seed_map_prototype_get_int32_key);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<MaybeGrowFastElements, Ptr<MaybeGrowFastElements>>: hash_with_seed(self, ptr: Ptr<MaybeGrowFastElements>, seed: usize) -> usize = Self::hash_with_seed_maybe_grow_fast_elements);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<MigrateMapIfNeeded, Ptr<MigrateMapIfNeeded>>: hash_with_seed(self, ptr: Ptr<MigrateMapIfNeeded>, seed: usize) -> usize = Self::hash_with_seed_migrate_map_if_needed);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<NewConsString, Ptr<NewConsString>>: hash_with_seed(self, ptr: Ptr<NewConsString>, seed: usize) -> usize = Self::hash_with_seed_new_cons_string);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<NumberToString, Ptr<NumberToString>>: hash_with_seed(self, ptr: Ptr<NumberToString>, seed: usize) -> usize = Self::hash_with_seed_number_to_string);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ObjectIsArray, Ptr<ObjectIsArray>>: hash_with_seed(self, ptr: Ptr<ObjectIsArray>, seed: usize) -> usize = Self::hash_with_seed_object_is_array);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Phi, Ptr<Phi>>: hash_with_seed(self, ptr: Ptr<Phi>, seed: usize) -> usize = Self::hash_with_seed_phi);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ProcessWasmArgument, Ptr<ProcessWasmArgument>>: hash_with_seed(self, ptr: Ptr<ProcessWasmArgument>, seed: usize) -> usize = Self::hash_with_seed_process_wasm_argument);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ReduceInterruptBudgetForLoop, Ptr<ReduceInterruptBudgetForLoop>>: hash_with_seed(self, ptr: Ptr<ReduceInterruptBudgetForLoop>, seed: usize) -> usize = Self::hash_with_seed_reduce_interrupt_budget_for_loop);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ReduceInterruptBudgetForReturn, Ptr<ReduceInterruptBudgetForReturn>>: hash_with_seed(self, ptr: Ptr<ReduceInterruptBudgetForReturn>, seed: usize) -> usize = Self::hash_with_seed_reduce_interrupt_budget_for_return);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<RegisterInput, Ptr<RegisterInput>>: hash_with_seed(self, ptr: Ptr<RegisterInput>, seed: usize) -> usize = Self::hash_with_seed_register_input);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<RestLength, Ptr<RestLength>>: hash_with_seed(self, ptr: Ptr<RestLength>, seed: usize) -> usize = Self::hash_with_seed_rest_length);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Retain, Ptr<Retain>>: hash_with_seed(self, ptr: Ptr<Retain>, seed: usize) -> usize = Self::hash_with_seed_retain);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Return, Ptr<Return>>: hash_with_seed(self, ptr: Ptr<Return>, seed: usize) -> usize = Self::hash_with_seed_return);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ReturnedValue, Ptr<ReturnedValue>>: hash_with_seed(self, ptr: Ptr<ReturnedValue>, seed: usize) -> usize = Self::hash_with_seed_returned_value);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<RootConstant, Ptr<RootConstant>>: hash_with_seed(self, ptr: Ptr<RootConstant>, seed: usize) -> usize = Self::hash_with_seed_root_constant);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<SetContinuationPreservedEmbedderData, Ptr<SetContinuationPreservedEmbedderData>>: hash_with_seed(self, ptr: Ptr<SetContinuationPreservedEmbedderData>, seed: usize) -> usize = Self::hash_with_seed_set_continuation_preserved_embedder_data);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<SetKeyedGeneric, Ptr<SetKeyedGeneric>>: hash_with_seed(self, ptr: Ptr<SetKeyedGeneric>, seed: usize) -> usize = Self::hash_with_seed_set_keyed_generic);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<SetNamedGeneric, Ptr<SetNamedGeneric>>: hash_with_seed(self, ptr: Ptr<SetNamedGeneric>, seed: usize) -> usize = Self::hash_with_seed_set_named_generic);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<SetPendingMessage, Ptr<SetPendingMessage>>: hash_with_seed(self, ptr: Ptr<SetPendingMessage>, seed: usize) -> usize = Self::hash_with_seed_set_pending_message);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<SetPrototypeHas, Ptr<SetPrototypeHas>>: hash_with_seed(self, ptr: Ptr<SetPrototypeHas>, seed: usize) -> usize = Self::hash_with_seed_set_prototype_has);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<SmiConstant, Ptr<SmiConstant>>: hash_with_seed(self, ptr: Ptr<SmiConstant>, seed: usize) -> usize = Self::hash_with_seed_smi_constant);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<SmiToString, Ptr<SmiToString>>: hash_with_seed(self, ptr: Ptr<SmiToString>, seed: usize) -> usize = Self::hash_with_seed_smi_to_string);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreContextSlotWithWriteBarrier, Ptr<StoreContextSlotWithWriteBarrier>>: hash_with_seed(self, ptr: Ptr<StoreContextSlotWithWriteBarrier>, seed: usize) -> usize = Self::hash_with_seed_store_context_slot_with_write_barrier);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreDoubleConstantTypedArrayElement, Ptr<StoreDoubleConstantTypedArrayElement>>: hash_with_seed(self, ptr: Ptr<StoreDoubleConstantTypedArrayElement>, seed: usize) -> usize = Self::hash_with_seed_store_double_constant_typed_array_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreDoubleDataViewElement, Ptr<StoreDoubleDataViewElement>>: hash_with_seed(self, ptr: Ptr<StoreDoubleDataViewElement>, seed: usize) -> usize = Self::hash_with_seed_store_double_data_view_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreDoubleTypedArrayElement, Ptr<StoreDoubleTypedArrayElement>>: hash_with_seed(self, ptr: Ptr<StoreDoubleTypedArrayElement>, seed: usize) -> usize = Self::hash_with_seed_store_double_typed_array_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreFixedArrayElementNoWriteBarrier, Ptr<StoreFixedArrayElementNoWriteBarrier>>: hash_with_seed(self, ptr: Ptr<StoreFixedArrayElementNoWriteBarrier>, seed: usize) -> usize = Self::hash_with_seed_store_fixed_array_element_no_write_barrier);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreFixedArrayElementWithWriteBarrier, Ptr<StoreFixedArrayElementWithWriteBarrier>>: hash_with_seed(self, ptr: Ptr<StoreFixedArrayElementWithWriteBarrier>, seed: usize) -> usize = Self::hash_with_seed_store_fixed_array_element_with_write_barrier);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreFixedDoubleArrayElement, Ptr<StoreFixedDoubleArrayElement>>: hash_with_seed(self, ptr: Ptr<StoreFixedDoubleArrayElement>, seed: usize) -> usize = Self::hash_with_seed_store_fixed_double_array_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreFixedDoubleArrayHole, Ptr<StoreFixedDoubleArrayHole>>: hash_with_seed(self, ptr: Ptr<StoreFixedDoubleArrayHole>, seed: usize) -> usize = Self::hash_with_seed_store_fixed_double_array_hole);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreFixedHoleyDoubleArrayElement, Ptr<StoreFixedHoleyDoubleArrayElement>>: hash_with_seed(self, ptr: Ptr<StoreFixedHoleyDoubleArrayElement>, seed: usize) -> usize = Self::hash_with_seed_store_fixed_holey_double_array_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreFloat64, Ptr<StoreFloat64>>: hash_with_seed(self, ptr: Ptr<StoreFloat64>, seed: usize) -> usize = Self::hash_with_seed_store_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreFloat64ContextCell, Ptr<StoreFloat64ContextCell>>: hash_with_seed(self, ptr: Ptr<StoreFloat64ContextCell>, seed: usize) -> usize = Self::hash_with_seed_store_float64_context_cell);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreGlobal, Ptr<StoreGlobal>>: hash_with_seed(self, ptr: Ptr<StoreGlobal>, seed: usize) -> usize = Self::hash_with_seed_store_global);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreInArrayLiteralGeneric, Ptr<StoreInArrayLiteralGeneric>>: hash_with_seed(self, ptr: Ptr<StoreInArrayLiteralGeneric>, seed: usize) -> usize = Self::hash_with_seed_store_in_array_literal_generic);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreInt32, Ptr<StoreInt32>>: hash_with_seed(self, ptr: Ptr<StoreInt32>, seed: usize) -> usize = Self::hash_with_seed_store_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreInt32ContextCell, Ptr<StoreInt32ContextCell>>: hash_with_seed(self, ptr: Ptr<StoreInt32ContextCell>, seed: usize) -> usize = Self::hash_with_seed_store_int32_context_cell);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreInt32DataViewElement, Ptr<StoreInt32DataViewElement>>: hash_with_seed(self, ptr: Ptr<StoreInt32DataViewElement>, seed: usize) -> usize = Self::hash_with_seed_store_int32_data_view_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreIntConstantTypedArrayElement, Ptr<StoreIntConstantTypedArrayElement>>: hash_with_seed(self, ptr: Ptr<StoreIntConstantTypedArrayElement>, seed: usize) -> usize = Self::hash_with_seed_store_int_constant_typed_array_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreIntTypedArrayElement, Ptr<StoreIntTypedArrayElement>>: hash_with_seed(self, ptr: Ptr<StoreIntTypedArrayElement>, seed: usize) -> usize = Self::hash_with_seed_store_int_typed_array_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreMap, Ptr<StoreMap>>: hash_with_seed(self, ptr: Ptr<StoreMap>, seed: usize) -> usize = Self::hash_with_seed_store_map);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreSmiContextCell, Ptr<StoreSmiContextCell>>: hash_with_seed(self, ptr: Ptr<StoreSmiContextCell>, seed: usize) -> usize = Self::hash_with_seed_store_smi_context_cell);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreTaggedFieldNoWriteBarrier, Ptr<StoreTaggedFieldNoWriteBarrier>>: hash_with_seed(self, ptr: Ptr<StoreTaggedFieldNoWriteBarrier>, seed: usize) -> usize = Self::hash_with_seed_store_tagged_field_no_write_barrier);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreTaggedFieldWithWriteBarrier, Ptr<StoreTaggedFieldWithWriteBarrier>>: hash_with_seed(self, ptr: Ptr<StoreTaggedFieldWithWriteBarrier>, seed: usize) -> usize = Self::hash_with_seed_store_tagged_field_with_write_barrier);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StoreTrustedPointerFieldWithWriteBarrier, Ptr<StoreTrustedPointerFieldWithWriteBarrier>>: hash_with_seed(self, ptr: Ptr<StoreTrustedPointerFieldWithWriteBarrier>, seed: usize) -> usize = Self::hash_with_seed_store_trusted_pointer_field_with_write_barrier);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StringAt, Ptr<StringAt>>: hash_with_seed(self, ptr: Ptr<StringAt>, seed: usize) -> usize = Self::hash_with_seed_string_at);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StringConcat, Ptr<StringConcat>>: hash_with_seed(self, ptr: Ptr<StringConcat>, seed: usize) -> usize = Self::hash_with_seed_string_concat);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StringEqual, Ptr<StringEqual>>: hash_with_seed(self, ptr: Ptr<StringEqual>, seed: usize) -> usize = Self::hash_with_seed_string_equal);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StringIndexOf, Ptr<StringIndexOf>>: hash_with_seed(self, ptr: Ptr<StringIndexOf>, seed: usize) -> usize = Self::hash_with_seed_string_index_of);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StringLength, Ptr<StringLength>>: hash_with_seed(self, ptr: Ptr<StringLength>, seed: usize) -> usize = Self::hash_with_seed_string_length);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StringLocaleCompareIntl, Ptr<StringLocaleCompareIntl>>: hash_with_seed(self, ptr: Ptr<StringLocaleCompareIntl>, seed: usize) -> usize = Self::hash_with_seed_string_locale_compare_intl);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StringSlice, Ptr<StringSlice>>: hash_with_seed(self, ptr: Ptr<StringSlice>, seed: usize) -> usize = Self::hash_with_seed_string_slice);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<StringSubstring, Ptr<StringSubstring>>: hash_with_seed(self, ptr: Ptr<StringSubstring>, seed: usize) -> usize = Self::hash_with_seed_string_substring);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Switch, Ptr<Switch>>: hash_with_seed(self, ptr: Ptr<Switch>, seed: usize) -> usize = Self::hash_with_seed_switch);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TaggedCountLeadingZeros, Ptr<TaggedCountLeadingZeros>>: hash_with_seed(self, ptr: Ptr<TaggedCountLeadingZeros>, seed: usize) -> usize = Self::hash_with_seed_tagged_count_leading_zeros);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TaggedEqual, Ptr<TaggedEqual>>: hash_with_seed(self, ptr: Ptr<TaggedEqual>, seed: usize) -> usize = Self::hash_with_seed_tagged_equal);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TaggedIndexConstant, Ptr<TaggedIndexConstant>>: hash_with_seed(self, ptr: Ptr<TaggedIndexConstant>, seed: usize) -> usize = Self::hash_with_seed_tagged_index_constant);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TaggedNotEqual, Ptr<TaggedNotEqual>>: hash_with_seed(self, ptr: Ptr<TaggedNotEqual>, seed: usize) -> usize = Self::hash_with_seed_tagged_not_equal);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TestInstanceOf, Ptr<TestInstanceOf>>: hash_with_seed(self, ptr: Ptr<TestInstanceOf>, seed: usize) -> usize = Self::hash_with_seed_test_instance_of);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TestTypeOf, Ptr<TestTypeOf>>: hash_with_seed(self, ptr: Ptr<TestTypeOf>, seed: usize) -> usize = Self::hash_with_seed_test_type_of);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TestUndetectable, Ptr<TestUndetectable>>: hash_with_seed(self, ptr: Ptr<TestUndetectable>, seed: usize) -> usize = Self::hash_with_seed_test_undetectable);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Throw, Ptr<Throw>>: hash_with_seed(self, ptr: Ptr<Throw>, seed: usize) -> usize = Self::hash_with_seed_throw);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ThrowIfNotCallable, Ptr<ThrowIfNotCallable>>: hash_with_seed(self, ptr: Ptr<ThrowIfNotCallable>, seed: usize) -> usize = Self::hash_with_seed_throw_if_not_callable);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ThrowIfNotSuperConstructor, Ptr<ThrowIfNotSuperConstructor>>: hash_with_seed(self, ptr: Ptr<ThrowIfNotSuperConstructor>, seed: usize) -> usize = Self::hash_with_seed_throw_if_not_super_constructor);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ThrowReferenceErrorIfTdzHole, Ptr<ThrowReferenceErrorIfTdzHole>>: hash_with_seed(self, ptr: Ptr<ThrowReferenceErrorIfTdzHole>, seed: usize) -> usize = Self::hash_with_seed_throw_reference_error_if_tdz_hole);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ThrowSuperAlreadyCalledIfNotTdzHole, Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>>: hash_with_seed(self, ptr: Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>, seed: usize) -> usize = Self::hash_with_seed_throw_super_already_called_if_not_tdz_hole);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ThrowSuperNotCalledIfTdzHole, Ptr<ThrowSuperNotCalledIfTdzHole>>: hash_with_seed(self, ptr: Ptr<ThrowSuperNotCalledIfTdzHole>, seed: usize) -> usize = Self::hash_with_seed_throw_super_not_called_if_tdz_hole);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ToBoolean, Ptr<ToBoolean>>: hash_with_seed(self, ptr: Ptr<ToBoolean>, seed: usize) -> usize = Self::hash_with_seed_to_boolean);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ToBooleanLogicalNot, Ptr<ToBooleanLogicalNot>>: hash_with_seed(self, ptr: Ptr<ToBooleanLogicalNot>, seed: usize) -> usize = Self::hash_with_seed_to_boolean_logical_not);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ToName, Ptr<ToName>>: hash_with_seed(self, ptr: Ptr<ToName>, seed: usize) -> usize = Self::hash_with_seed_to_name);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ToNumberOrNumeric, Ptr<ToNumberOrNumeric>>: hash_with_seed(self, ptr: Ptr<ToNumberOrNumeric>, seed: usize) -> usize = Self::hash_with_seed_to_number_or_numeric);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ToObject, Ptr<ToObject>>: hash_with_seed(self, ptr: Ptr<ToObject>, seed: usize) -> usize = Self::hash_with_seed_to_object);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<ToString, Ptr<ToString>>: hash_with_seed(self, ptr: Ptr<ToString>, seed: usize) -> usize = Self::hash_with_seed_to_string);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TransitionAndStoreArrayElement, Ptr<TransitionAndStoreArrayElement>>: hash_with_seed(self, ptr: Ptr<TransitionAndStoreArrayElement>, seed: usize) -> usize = Self::hash_with_seed_transition_and_store_array_element);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TransitionElementsKind, Ptr<TransitionElementsKind>>: hash_with_seed(self, ptr: Ptr<TransitionElementsKind>, seed: usize) -> usize = Self::hash_with_seed_transition_elements_kind);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TransitionElementsKindOrCheckMap, Ptr<TransitionElementsKindOrCheckMap>>: hash_with_seed(self, ptr: Ptr<TransitionElementsKindOrCheckMap>, seed: usize) -> usize = Self::hash_with_seed_transition_elements_kind_or_check_map);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Trap, Ptr<Trap>>: hash_with_seed(self, ptr: Ptr<Trap>, seed: usize) -> usize = Self::hash_with_seed_trap);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TruncateCheckedNumberAsSafeIntToInt32, Ptr<TruncateCheckedNumberAsSafeIntToInt32>>: hash_with_seed(self, ptr: Ptr<TruncateCheckedNumberAsSafeIntToInt32>, seed: usize) -> usize = Self::hash_with_seed_truncate_checked_number_as_safe_int_to_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TruncateCheckedNumberOrOddballToInt32, Ptr<TruncateCheckedNumberOrOddballToInt32>>: hash_with_seed(self, ptr: Ptr<TruncateCheckedNumberOrOddballToInt32>, seed: usize) -> usize = Self::hash_with_seed_truncate_checked_number_or_oddball_to_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TruncateFloat64AsSafeIntToInt32, Ptr<TruncateFloat64AsSafeIntToInt32>>: hash_with_seed(self, ptr: Ptr<TruncateFloat64AsSafeIntToInt32>, seed: usize) -> usize = Self::hash_with_seed_truncate_float64_as_safe_int_to_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TruncateFloat64ToInt32, Ptr<TruncateFloat64ToInt32>>: hash_with_seed(self, ptr: Ptr<TruncateFloat64ToInt32>, seed: usize) -> usize = Self::hash_with_seed_truncate_float64_to_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TruncateHoleyFloat64AsSafeIntToInt32, Ptr<TruncateHoleyFloat64AsSafeIntToInt32>>: hash_with_seed(self, ptr: Ptr<TruncateHoleyFloat64AsSafeIntToInt32>, seed: usize) -> usize = Self::hash_with_seed_truncate_holey_float64_as_safe_int_to_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TruncateHoleyFloat64ToInt32, Ptr<TruncateHoleyFloat64ToInt32>>: hash_with_seed(self, ptr: Ptr<TruncateHoleyFloat64ToInt32>, seed: usize) -> usize = Self::hash_with_seed_truncate_holey_float64_to_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TruncateUint32ToInt32, Ptr<TruncateUint32ToInt32>>: hash_with_seed(self, ptr: Ptr<TruncateUint32ToInt32>, seed: usize) -> usize = Self::hash_with_seed_truncate_uint32_to_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TruncateUnsafeNumberAsSafeIntToInt32, Ptr<TruncateUnsafeNumberAsSafeIntToInt32>>: hash_with_seed(self, ptr: Ptr<TruncateUnsafeNumberAsSafeIntToInt32>, seed: usize) -> usize = Self::hash_with_seed_truncate_unsafe_number_as_safe_int_to_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TruncateUnsafeNumberOrOddballToInt32, Ptr<TruncateUnsafeNumberOrOddballToInt32>>: hash_with_seed(self, ptr: Ptr<TruncateUnsafeNumberOrOddballToInt32>, seed: usize) -> usize = Self::hash_with_seed_truncate_unsafe_number_or_oddball_to_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TrustedConstant, Ptr<TrustedConstant>>: hash_with_seed(self, ptr: Ptr<TrustedConstant>, seed: usize) -> usize = Self::hash_with_seed_trusted_constant);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<TurbofanStaticAssert, Ptr<TurbofanStaticAssert>>: hash_with_seed(self, ptr: Ptr<TurbofanStaticAssert>, seed: usize) -> usize = Self::hash_with_seed_turbofan_static_assert);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Uint32Constant, Ptr<Uint32Constant>>: hash_with_seed(self, ptr: Ptr<Uint32Constant>, seed: usize) -> usize = Self::hash_with_seed_uint32_constant);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Uint32ToNumber, Ptr<Uint32ToNumber>>: hash_with_seed(self, ptr: Ptr<Uint32ToNumber>, seed: usize) -> usize = Self::hash_with_seed_uint32_to_number);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<Uint32ToUint8Clamped, Ptr<Uint32ToUint8Clamped>>: hash_with_seed(self, ptr: Ptr<Uint32ToUint8Clamped>, seed: usize) -> usize = Self::hash_with_seed_uint32_to_uint8_clamped);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<UnsafeFloat64ToHoleyFloat64, Ptr<UnsafeFloat64ToHoleyFloat64>>: hash_with_seed(self, ptr: Ptr<UnsafeFloat64ToHoleyFloat64>, seed: usize) -> usize = Self::hash_with_seed_unsafe_float64_to_holey_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<UnsafeFloat64ToInt32, Ptr<UnsafeFloat64ToInt32>>: hash_with_seed(self, ptr: Ptr<UnsafeFloat64ToInt32>, seed: usize) -> usize = Self::hash_with_seed_unsafe_float64_to_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<UnsafeHoleyFloat64ToFloat64, Ptr<UnsafeHoleyFloat64ToFloat64>>: hash_with_seed(self, ptr: Ptr<UnsafeHoleyFloat64ToFloat64>, seed: usize) -> usize = Self::hash_with_seed_unsafe_holey_float64_to_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<UnsafeHoleyFloat64ToInt32, Ptr<UnsafeHoleyFloat64ToInt32>>: hash_with_seed(self, ptr: Ptr<UnsafeHoleyFloat64ToInt32>, seed: usize) -> usize = Self::hash_with_seed_unsafe_holey_float64_to_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<UnsafeInt32ToUint32, Ptr<UnsafeInt32ToUint32>>: hash_with_seed(self, ptr: Ptr<UnsafeInt32ToUint32>, seed: usize) -> usize = Self::hash_with_seed_unsafe_int32_to_uint32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<UnsafeNumberOrOddballToFloat64, Ptr<UnsafeNumberOrOddballToFloat64>>: hash_with_seed(self, ptr: Ptr<UnsafeNumberOrOddballToFloat64>, seed: usize) -> usize = Self::hash_with_seed_unsafe_number_or_oddball_to_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<UnsafeNumberOrOddballToHoleyFloat64, Ptr<UnsafeNumberOrOddballToHoleyFloat64>>: hash_with_seed(self, ptr: Ptr<UnsafeNumberOrOddballToHoleyFloat64>, seed: usize) -> usize = Self::hash_with_seed_unsafe_number_or_oddball_to_holey_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<UnsafeNumberToFloat64, Ptr<UnsafeNumberToFloat64>>: hash_with_seed(self, ptr: Ptr<UnsafeNumberToFloat64>, seed: usize) -> usize = Self::hash_with_seed_unsafe_number_to_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<UnsafeSmiTagFloat64, Ptr<UnsafeSmiTagFloat64>>: hash_with_seed(self, ptr: Ptr<UnsafeSmiTagFloat64>, seed: usize) -> usize = Self::hash_with_seed_unsafe_smi_tag_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<UnsafeSmiTagHoleyFloat64, Ptr<UnsafeSmiTagHoleyFloat64>>: hash_with_seed(self, ptr: Ptr<UnsafeSmiTagHoleyFloat64>, seed: usize) -> usize = Self::hash_with_seed_unsafe_smi_tag_holey_float64);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<UnsafeSmiTagInt32, Ptr<UnsafeSmiTagInt32>>: hash_with_seed(self, ptr: Ptr<UnsafeSmiTagInt32>, seed: usize) -> usize = Self::hash_with_seed_unsafe_smi_tag_int32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<UnsafeSmiTagIntPtr, Ptr<UnsafeSmiTagIntPtr>>: hash_with_seed(self, ptr: Ptr<UnsafeSmiTagIntPtr>, seed: usize) -> usize = Self::hash_with_seed_unsafe_smi_tag_int_ptr);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<UnsafeSmiTagUint32, Ptr<UnsafeSmiTagUint32>>: hash_with_seed(self, ptr: Ptr<UnsafeSmiTagUint32>, seed: usize) -> usize = Self::hash_with_seed_unsafe_smi_tag_uint32);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<UnsafeSmiUntag, Ptr<UnsafeSmiUntag>>: hash_with_seed(self, ptr: Ptr<UnsafeSmiUntag>, seed: usize) -> usize = Self::hash_with_seed_unsafe_smi_untag);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<UnwrapStringWrapper, Ptr<UnwrapStringWrapper>>: hash_with_seed(self, ptr: Ptr<UnwrapStringWrapper>, seed: usize) -> usize = Self::hash_with_seed_unwrap_string_wrapper);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<UpdateJSArrayLength, Ptr<UpdateJSArrayLength>>: hash_with_seed(self, ptr: Ptr<UpdateJSArrayLength>, seed: usize) -> usize = Self::hash_with_seed_update_js_array_length);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<VirtualObject, Ptr<VirtualObject>>: hash_with_seed(self, ptr: Ptr<VirtualObject>, seed: usize) -> usize = Self::hash_with_seed_ptr::<VirtualObject>);
rt::forward!(HashEqHash<Ptr<ValueNode>> as HashWithSeed_2<Phi, Ptr<Phi>>: hash_with_seed(self, ptr: Ptr<Phi>, seed: usize) -> usize = Self::hash_with_seed_ptr::<Phi>);
rt::forward!(HashEqHash<Ptr<NodeBase>> as HashWithSeed_2<WeakMapPrototypeGet, Ptr<WeakMapPrototypeGet>>: hash_with_seed(self, ptr: Ptr<WeakMapPrototypeGet>, seed: usize) -> usize = Self::hash_with_seed_weak_map_prototype_get);
rt::forward!(HashEqHash<Ptr<ValueNode>> as HashWithSeed_2<CheckedSmiSizedInt32, Ptr<CheckedSmiSizedInt32>>: hash_with_seed(self, ptr: Ptr<CheckedSmiSizedInt32>, seed: usize) -> usize = Self::hash_with_seed_checked_smi_sized_int32);

impl CallWithValue<HeapObjectHeader, HeapObjectHeader, Ptr<HeapObjectHeader>> for HashEqEq<Ptr<HeapObjectHeader>> {
    #[inline(always)]
    unsafe fn call(&self, a: Ptr<HeapObjectHeader>, b: Ptr<HeapObjectHeader>) -> bool {
        HashEqEq::<Ptr<HeapObjectHeader>>::call(*self, a, b)
    }
}

#[cfg(feature = "redline")]
impl CallWithValue<Binding, Binding, Ptr<Binding>> for HashEqEq<Ptr<Binding>> {
    #[inline(always)]
    unsafe fn call(&self, a: Ptr<Binding>, b: Ptr<Binding>) -> bool { HashEqEq::<Ptr<Binding>>::call(*self, a, b) }
}

#[cfg(feature = "redline")]
rt::forward!(HashEqEq<Ptr<Node>> as CallWithValue<Node, Node, Ptr<Node>>: call(self, a: Ptr<Node>, b: Ptr<Node>) -> bool = Self::call);
rt::forward!(HashEqEq<Ptr<AstRawString>> as CallWithValue<AstRawString, AstRawString, Ptr<AstRawString>>: call(self, a: Ptr<AstRawString>, b: Ptr<AstRawString>) -> bool = Self::call);
rt::forward!(HashEqEq<Ptr<Instruction>> as CallWithValue<Instruction, Instruction, Ptr<Instruction>>: call(self, a: Ptr<Instruction>, b: Ptr<Instruction>) -> bool = Self::call);
rt::forward!(HashEqEq<Ptr<AllocateOp>> as CallWithValue<AllocateOp, AllocateOp, Ptr<AllocateOp>>: call(self, a: Ptr<AllocateOp>, b: Ptr<AllocateOp>) -> bool = Self::call);
rt::forward!(HashEqEq<Ptr<PackNode>> as CallWithValue<PackNode, PackNode, Ptr<PackNode>>: call(self, a: Ptr<PackNode>, b: Ptr<PackNode>) -> bool = Self::call);

impl CallWithValue<BasicBlock, BasicBlock, Ptr<BasicBlock>> for HashEqEq<Ptr<BasicBlock>> {
    #[inline(always)]
    unsafe fn call(&self, a: Ptr<BasicBlock>, b: Ptr<BasicBlock>) -> bool {
        HashEqEq::<Ptr<BasicBlock>>::call(*self, a, b)
    }
}

rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, NodeBase, Ptr<NodeBase>>: call(self, a: Ptr<NodeBase>, b: Ptr<NodeBase>) -> bool = Self::call);
rt::forward!(HashEqEq<Ptr<BasePage>> as CallWithValue<BasePage, BasePage, Ptr<BasePage>>: call(self, a: Ptr<BasePage>, b: Ptr<BasePage>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(HashEqEq<Ptr<DFAState>> as CallWithValue<DFAState, DFAState, Ptr<DFAState>>: call(self, a: Ptr<DFAState>, b: Ptr<DFAState>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(HashEqEq<Ptr<Regexp>> as CallWithValue<Regexp, Regexp, Ptr<Regexp>>: call(self, a: Ptr<Regexp>, b: Ptr<Regexp>) -> bool = Self::call);
#[cfg(feature = "redline")]
rt::forward!(HashEqEq<Ptr<Scope>> as CallWithValue<Scope, Scope, Ptr<Scope>>: call(self, a: Ptr<Scope>, b: Ptr<Scope>) -> bool = Self::call);
rt::forward!(HashEqEq<Ptr<Isolate>> as CallWithValue<Isolate, Isolate, Ptr<Isolate>>: call(self, a: Ptr<Isolate>, b: Ptr<Isolate>) -> bool = Self::call);
rt::forward!(HashEqEq<Ptr<MutablePage>> as CallWithValue<MutablePage, MutablePage, Ptr<MutablePage>>: call(self, a: Ptr<MutablePage>, b: Ptr<MutablePage>) -> bool = Self::call);
rt::forward!(HashEqEq<Ptr<NormalPage>> as CallWithValue<NormalPage, NormalPage, Ptr<NormalPage>>: call(self, a: Ptr<NormalPage>, b: Ptr<NormalPage>) -> bool = Self::call);
rt::forward!(HashEqEq<Ptr<Block>> as CallWithValue<Block, Block, Ptr<Block>>: call(self, a: Ptr<Block>, b: Ptr<Block>) -> bool = Self::call);
rt::forward!(HashEqEq<Ptr<DeoptFrame>> as CallWithValue<DeoptFrame, DeoptFrame, Ptr<DeoptFrame>>: call(self, a: Ptr<DeoptFrame>, b: Ptr<DeoptFrame>) -> bool = Self::call);
rt::forward!(HashEqEq<Ptr<InlinedAllocation>> as CallWithValue<InlinedAllocation, InlinedAllocation, Ptr<InlinedAllocation>>: call(self, a: Ptr<InlinedAllocation>, b: Ptr<InlinedAllocation>) -> bool = Self::call);
rt::forward!(HashEqEq<Ptr<LoadTaggedField>> as CallWithValue<LoadTaggedField, LoadTaggedField, Ptr<LoadTaggedField>>: call(self, a: Ptr<LoadTaggedField>, b: Ptr<LoadTaggedField>) -> bool = Self::call);
rt::forward!(HashEqEq<Ptr<Phi>> as CallWithValue<Phi, Phi, Ptr<Phi>>: call(self, a: Ptr<Phi>, b: Ptr<Phi>) -> bool = Self::call);
rt::forward!(HashEqEq<Ptr<ValueNode>> as CallWithValue<ValueNode, ValueNode, Ptr<ValueNode>>: call(self, a: Ptr<ValueNode>, b: Ptr<ValueNode>) -> bool = Self::call);
rt::forward!(HashEqEq<Ptr<VirtualObject>> as CallWithValue<VirtualObject, VirtualObject, Ptr<VirtualObject>>: call(self, a: Ptr<VirtualObject>, b: Ptr<VirtualObject>) -> bool = Self::call);
#[cfg(feature = "redline")]
rt::forward!(HashEqEq<Ptr<Node>> as CallWithValue<Node, Identifier, Ptr<Identifier>>: call(self, a: Ptr<Node>, b: Ptr<Identifier>) -> bool = Self::call_identifier);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Abort, Ptr<Abort>>: call(self, a: Ptr<NodeBase>, b: Ptr<Abort>) -> bool = Self::call_abort);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, AllocateElementsArray, Ptr<AllocateElementsArray>>: call(self, a: Ptr<NodeBase>, b: Ptr<AllocateElementsArray>) -> bool = Self::call_allocate_elements_array);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, AllocationBlock, Ptr<AllocationBlock>>: call(self, a: Ptr<NodeBase>, b: Ptr<AllocationBlock>) -> bool = Self::call_allocation_block);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ArgumentsElements, Ptr<ArgumentsElements>>: call(self, a: Ptr<NodeBase>, b: Ptr<ArgumentsElements>) -> bool = Self::call_arguments_elements);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ArgumentsLength, Ptr<ArgumentsLength>>: call(self, a: Ptr<NodeBase>, b: Ptr<ArgumentsLength>) -> bool = Self::call_arguments_length);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, AssertEscapeAnalysisElided, Ptr<AssertEscapeAnalysisElided>>: call(self, a: Ptr<NodeBase>, b: Ptr<AssertEscapeAnalysisElided>) -> bool = Self::call_assert_escape_analysis_elided);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, AssertInt32, Ptr<AssertInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<AssertInt32>) -> bool = Self::call_assert_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, AssertPeeled, Ptr<AssertPeeled>>: call(self, a: Ptr<NodeBase>, b: Ptr<AssertPeeled>) -> bool = Self::call_assert_peeled);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, AssertRangeFloat64, Ptr<AssertRangeFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<AssertRangeFloat64>) -> bool = Self::call_assert_range_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, AssertRangeInt32, Ptr<AssertRangeInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<AssertRangeInt32>) -> bool = Self::call_assert_range_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, AssumeMap, Ptr<AssumeMap>>: call(self, a: Ptr<NodeBase>, b: Ptr<AssumeMap>) -> bool = Self::call_assume_map);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, AssumeType, Ptr<AssumeType>>: call(self, a: Ptr<NodeBase>, b: Ptr<AssumeType>) -> bool = Self::call_assume_type);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BigIntBinaryOperation, Ptr<BigIntBinaryOperation>>: call(self, a: Ptr<NodeBase>, b: Ptr<BigIntBinaryOperation>) -> bool = Self::call_bigint_binary_operation);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BigIntCompare, Ptr<BigIntCompare>>: call(self, a: Ptr<NodeBase>, b: Ptr<BigIntCompare>) -> bool = Self::call_bigint_compare);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BigIntNegate, Ptr<BigIntNegate>>: call(self, a: Ptr<NodeBase>, b: Ptr<BigIntNegate>) -> bool = Self::call_bigint_negate);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BranchIfFloat64Compare, Ptr<BranchIfFloat64Compare>>: call(self, a: Ptr<NodeBase>, b: Ptr<BranchIfFloat64Compare>) -> bool = Self::call_branch_if_float64_compare);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BranchIfFloat64IsHole, Ptr<BranchIfFloat64IsHole>>: call(self, a: Ptr<NodeBase>, b: Ptr<BranchIfFloat64IsHole>) -> bool = Self::call_branch_if_float64_is_hole);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BranchIfFloat64IsUndefinedOrHole, Ptr<BranchIfFloat64IsUndefinedOrHole>>: call(self, a: Ptr<NodeBase>, b: Ptr<BranchIfFloat64IsUndefinedOrHole>) -> bool = Self::call_branch_if_float64_is_undefined_or_hole);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BranchIfFloat64ToBooleanTrue, Ptr<BranchIfFloat64ToBooleanTrue>>: call(self, a: Ptr<NodeBase>, b: Ptr<BranchIfFloat64ToBooleanTrue>) -> bool = Self::call_branch_if_float64_to_boolean_true);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BranchIfHoleyFloat64ToBooleanTrue, Ptr<BranchIfHoleyFloat64ToBooleanTrue>>: call(self, a: Ptr<NodeBase>, b: Ptr<BranchIfHoleyFloat64ToBooleanTrue>) -> bool = Self::call_branch_if_holey_float64_to_boolean_true);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BranchIfInt32BitwiseAndNonZero, Ptr<BranchIfInt32BitwiseAndNonZero>>: call(self, a: Ptr<NodeBase>, b: Ptr<BranchIfInt32BitwiseAndNonZero>) -> bool = Self::call_branch_if_int32_bitwise_and_non_zero);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BranchIfInt32Compare, Ptr<BranchIfInt32Compare>>: call(self, a: Ptr<NodeBase>, b: Ptr<BranchIfInt32Compare>) -> bool = Self::call_branch_if_int32_compare);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BranchIfInt32ToBooleanTrue, Ptr<BranchIfInt32ToBooleanTrue>>: call(self, a: Ptr<NodeBase>, b: Ptr<BranchIfInt32ToBooleanTrue>) -> bool = Self::call_branch_if_int32_to_boolean_true);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BranchIfIntPtrToBooleanTrue, Ptr<BranchIfIntPtrToBooleanTrue>>: call(self, a: Ptr<NodeBase>, b: Ptr<BranchIfIntPtrToBooleanTrue>) -> bool = Self::call_branch_if_int_ptr_to_boolean_true);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BranchIfJSReceiver, Ptr<BranchIfJSReceiver>>: call(self, a: Ptr<NodeBase>, b: Ptr<BranchIfJSReceiver>) -> bool = Self::call_branch_if_js_receiver);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BranchIfReferenceEqual, Ptr<BranchIfReferenceEqual>>: call(self, a: Ptr<NodeBase>, b: Ptr<BranchIfReferenceEqual>) -> bool = Self::call_branch_if_reference_equal);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BranchIfRootConstant, Ptr<BranchIfRootConstant>>: call(self, a: Ptr<NodeBase>, b: Ptr<BranchIfRootConstant>) -> bool = Self::call_branch_if_root_constant);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BranchIfSmi, Ptr<BranchIfSmi>>: call(self, a: Ptr<NodeBase>, b: Ptr<BranchIfSmi>) -> bool = Self::call_branch_if_smi);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BranchIfToBooleanTrue, Ptr<BranchIfToBooleanTrue>>: call(self, a: Ptr<NodeBase>, b: Ptr<BranchIfToBooleanTrue>) -> bool = Self::call_branch_if_to_boolean_true);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BranchIfTypedArrayBounds, Ptr<BranchIfTypedArrayBounds>>: call(self, a: Ptr<NodeBase>, b: Ptr<BranchIfTypedArrayBounds>) -> bool = Self::call_branch_if_typed_array_bounds);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BranchIfUint32Compare, Ptr<BranchIfUint32Compare>>: call(self, a: Ptr<NodeBase>, b: Ptr<BranchIfUint32Compare>) -> bool = Self::call_branch_if_uint32_compare);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BranchIfUndefinedOrNull, Ptr<BranchIfUndefinedOrNull>>: call(self, a: Ptr<NodeBase>, b: Ptr<BranchIfUndefinedOrNull>) -> bool = Self::call_branch_if_undefined_or_null);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BranchIfUndetectable, Ptr<BranchIfUndetectable>>: call(self, a: Ptr<NodeBase>, b: Ptr<BranchIfUndetectable>) -> bool = Self::call_branch_if_undetectable);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BuiltinStringFromCharCode, Ptr<BuiltinStringFromCharCode>>: call(self, a: Ptr<NodeBase>, b: Ptr<BuiltinStringFromCharCode>) -> bool = Self::call_builtin_string_from_char_code);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, BuiltinStringPrototypeCharCodeOrCodePointAt, Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>>: call(self, a: Ptr<NodeBase>, b: Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>) -> bool = Self::call_builtin_string_prototype_char_code_or_code_point_at);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Call, Ptr<Call>>: call(self, a: Ptr<NodeBase>, b: Ptr<Call>) -> bool = Self::call_call);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CallBuiltin, Ptr<CallBuiltin>>: call(self, a: Ptr<NodeBase>, b: Ptr<CallBuiltin>) -> bool = Self::call_call_builtin);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CallForwardVarargs, Ptr<CallForwardVarargs>>: call(self, a: Ptr<NodeBase>, b: Ptr<CallForwardVarargs>) -> bool = Self::call_call_forward_varargs);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CallKnownApiFunction, Ptr<CallKnownApiFunction>>: call(self, a: Ptr<NodeBase>, b: Ptr<CallKnownApiFunction>) -> bool = Self::call_call_known_api_function);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CallKnownBuiltin, Ptr<CallKnownBuiltin>>: call(self, a: Ptr<NodeBase>, b: Ptr<CallKnownBuiltin>) -> bool = Self::call_call_known_builtin);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CallKnownJSFunction, Ptr<CallKnownJSFunction>>: call(self, a: Ptr<NodeBase>, b: Ptr<CallKnownJSFunction>) -> bool = Self::call_call_known_js_function);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CallRuntime, Ptr<CallRuntime>>: call(self, a: Ptr<NodeBase>, b: Ptr<CallRuntime>) -> bool = Self::call_call_runtime);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CallSelf, Ptr<CallSelf>>: call(self, a: Ptr<NodeBase>, b: Ptr<CallSelf>) -> bool = Self::call_call_self);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CallWithArrayLike, Ptr<CallWithArrayLike>>: call(self, a: Ptr<NodeBase>, b: Ptr<CallWithArrayLike>) -> bool = Self::call_call_with_array_like);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CallWithSpread, Ptr<CallWithSpread>>: call(self, a: Ptr<NodeBase>, b: Ptr<CallWithSpread>) -> bool = Self::call_call_with_spread);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ChangeFloat64ToHoleyFloat64, Ptr<ChangeFloat64ToHoleyFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<ChangeFloat64ToHoleyFloat64>) -> bool = Self::call_change_float64_to_holey_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ChangeInt32ToFloat64, Ptr<ChangeInt32ToFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<ChangeInt32ToFloat64>) -> bool = Self::call_change_int32_to_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ChangeInt32ToHoleyFloat64, Ptr<ChangeInt32ToHoleyFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<ChangeInt32ToHoleyFloat64>) -> bool = Self::call_change_int32_to_holey_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ChangeIntPtrToFloat64, Ptr<ChangeIntPtrToFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<ChangeIntPtrToFloat64>) -> bool = Self::call_change_int_ptr_to_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ChangeUint32ToFloat64, Ptr<ChangeUint32ToFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<ChangeUint32ToFloat64>) -> bool = Self::call_change_uint32_to_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ChangeUint32ToHoleyFloat64, Ptr<ChangeUint32ToHoleyFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<ChangeUint32ToHoleyFloat64>) -> bool = Self::call_change_uint32_to_holey_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckCacheIndicesNotCleared, Ptr<CheckCacheIndicesNotCleared>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckCacheIndicesNotCleared>) -> bool = Self::call_check_cache_indices_not_cleared);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckConstructResult, Ptr<CheckConstructResult>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckConstructResult>) -> bool = Self::call_check_construct_result);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckDerivedConstructResult, Ptr<CheckDerivedConstructResult>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckDerivedConstructResult>) -> bool = Self::call_check_derived_construct_result);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckDetectableCallable, Ptr<CheckDetectableCallable>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckDetectableCallable>) -> bool = Self::call_check_detectable_callable);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckDynamicValue, Ptr<CheckDynamicValue>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckDynamicValue>) -> bool = Self::call_check_dynamic_value);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckFloat64IsSmi, Ptr<CheckFloat64IsSmi>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckFloat64IsSmi>) -> bool = Self::call_check_float64_is_smi);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckFloat64SameValue, Ptr<CheckFloat64SameValue>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckFloat64SameValue>) -> bool = Self::call_check_float64_same_value);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckHeapObject, Ptr<CheckHeapObject>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckHeapObject>) -> bool = Self::call_check_heap_object);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckHoleyFloat64IsSmi, Ptr<CheckHoleyFloat64IsSmi>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckHoleyFloat64IsSmi>) -> bool = Self::call_check_holey_float64_is_smi);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckHoleyFloat64NotHoleOrUndefined, Ptr<CheckHoleyFloat64NotHoleOrUndefined>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckHoleyFloat64NotHoleOrUndefined>) -> bool = Self::call_check_holey_float64_not_hole_or_undefined);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckHomomorphicMap, Ptr<CheckHomomorphicMap>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckHomomorphicMap>) -> bool = Self::call_check_homomorphic_map);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckInstanceType, Ptr<CheckInstanceType>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckInstanceType>) -> bool = Self::call_check_instance_type);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckInt32Condition, Ptr<CheckInt32Condition>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckInt32Condition>) -> bool = Self::call_check_int32_condition);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckInt32IsSmi, Ptr<CheckInt32IsSmi>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckInt32IsSmi>) -> bool = Self::call_check_int32_is_smi);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckIntPtrIsSmi, Ptr<CheckIntPtrIsSmi>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckIntPtrIsSmi>) -> bool = Self::call_check_int_ptr_is_smi);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckJSDataViewBounds, Ptr<CheckJSDataViewBounds>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckJSDataViewBounds>) -> bool = Self::call_check_js_data_view_bounds);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckJSReceiverOrNullOrUndefined, Ptr<CheckJSReceiverOrNullOrUndefined>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckJSReceiverOrNullOrUndefined>) -> bool = Self::call_check_js_receiver_or_null_or_undefined);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckMaglevType, Ptr<CheckMaglevType>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckMaglevType>) -> bool = Self::call_check_maglev_type);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckMaps, Ptr<CheckMaps>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckMaps>) -> bool = Self::call_check_maps);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckMapsWithAlreadyLoadedMap, Ptr<CheckMapsWithAlreadyLoadedMap>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckMapsWithAlreadyLoadedMap>) -> bool = Self::call_check_maps_with_already_loaded_map);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckMapsWithMigration, Ptr<CheckMapsWithMigration>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckMapsWithMigration>) -> bool = Self::call_check_maps_with_migration);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckMapsWithMigrationAndDeopt, Ptr<CheckMapsWithMigrationAndDeopt>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckMapsWithMigrationAndDeopt>) -> bool = Self::call_check_maps_with_migration_and_deopt);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckNotHole, Ptr<CheckNotHole>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckNotHole>) -> bool = Self::call_check_not_hole);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckNotUndefined, Ptr<CheckNotUndefined>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckNotUndefined>) -> bool = Self::call_check_not_undefined);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckNumber, Ptr<CheckNumber>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckNumber>) -> bool = Self::call_check_number);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckSmi, Ptr<CheckSmi>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckSmi>) -> bool = Self::call_check_smi);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckString, Ptr<CheckString>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckString>) -> bool = Self::call_check_string);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckStringOrOddball, Ptr<CheckStringOrOddball>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckStringOrOddball>) -> bool = Self::call_check_string_or_oddball);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckStringOrStringWrapper, Ptr<CheckStringOrStringWrapper>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckStringOrStringWrapper>) -> bool = Self::call_check_string_or_string_wrapper);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckSymbol, Ptr<CheckSymbol>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckSymbol>) -> bool = Self::call_check_symbol);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckTypedArrayBounds, Ptr<CheckTypedArrayBounds>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckTypedArrayBounds>) -> bool = Self::call_check_typed_array_bounds);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckTypedArrayValid, Ptr<CheckTypedArrayValid>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckTypedArrayValid>) -> bool = Self::call_check_typed_array_valid);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckUint32IsSmi, Ptr<CheckUint32IsSmi>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckUint32IsSmi>) -> bool = Self::call_check_uint32_is_smi);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckValue, Ptr<CheckValue>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckValue>) -> bool = Self::call_check_value);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckValueEqualsInt32, Ptr<CheckValueEqualsInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckValueEqualsInt32>) -> bool = Self::call_check_value_equals_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckValueEqualsString, Ptr<CheckValueEqualsString>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckValueEqualsString>) -> bool = Self::call_check_value_equals_string);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedFloat64ToInt32, Ptr<CheckedFloat64ToInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedFloat64ToInt32>) -> bool = Self::call_checked_float64_to_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedFloat64ToSmiSizedInt32, Ptr<CheckedFloat64ToSmiSizedInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedFloat64ToSmiSizedInt32>) -> bool = Self::call_checked_float64_to_smi_sized_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedFloat64ToUint32, Ptr<CheckedFloat64ToUint32>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedFloat64ToUint32>) -> bool = Self::call_checked_float64_to_uint32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedHoleyFloat64ToFloat64, Ptr<CheckedHoleyFloat64ToFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedHoleyFloat64ToFloat64>) -> bool = Self::call_checked_holey_float64_to_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedHoleyFloat64ToInt32, Ptr<CheckedHoleyFloat64ToInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedHoleyFloat64ToInt32>) -> bool = Self::call_checked_holey_float64_to_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedHoleyFloat64ToSmiSizedInt32, Ptr<CheckedHoleyFloat64ToSmiSizedInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedHoleyFloat64ToSmiSizedInt32>) -> bool = Self::call_checked_holey_float64_to_smi_sized_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedHoleyFloat64ToUint32, Ptr<CheckedHoleyFloat64ToUint32>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedHoleyFloat64ToUint32>) -> bool = Self::call_checked_holey_float64_to_uint32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedInt32ToUint32, Ptr<CheckedInt32ToUint32>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedInt32ToUint32>) -> bool = Self::call_checked_int32_to_uint32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedIntPtrToInt32, Ptr<CheckedIntPtrToInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedIntPtrToInt32>) -> bool = Self::call_checked_int_ptr_to_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedIntPtrToUint32, Ptr<CheckedIntPtrToUint32>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedIntPtrToUint32>) -> bool = Self::call_checked_int_ptr_to_uint32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedInternalizedString, Ptr<CheckedInternalizedString>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedInternalizedString>) -> bool = Self::call_checked_internalized_string);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedNumberOrOddballToFloat64, Ptr<CheckedNumberOrOddballToFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedNumberOrOddballToFloat64>) -> bool = Self::call_checked_number_or_oddball_to_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedNumberOrOddballToHoleyFloat64, Ptr<CheckedNumberOrOddballToHoleyFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedNumberOrOddballToHoleyFloat64>) -> bool = Self::call_checked_number_or_oddball_to_holey_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedNumberOrOddballToUint8Clamped, Ptr<CheckedNumberOrOddballToUint8Clamped>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedNumberOrOddballToUint8Clamped>) -> bool = Self::call_checked_number_or_oddball_to_uint8_clamped);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedNumberToFloat64, Ptr<CheckedNumberToFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedNumberToFloat64>) -> bool = Self::call_checked_number_to_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedNumberToInt32, Ptr<CheckedNumberToInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedNumberToInt32>) -> bool = Self::call_checked_number_to_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedObjectToIndex, Ptr<CheckedObjectToIndex>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedObjectToIndex>) -> bool = Self::call_checked_object_to_index);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedSmiDecrement, Ptr<CheckedSmiDecrement>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedSmiDecrement>) -> bool = Self::call_checked_smi_decrement);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedSmiIncrement, Ptr<CheckedSmiIncrement>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedSmiIncrement>) -> bool = Self::call_checked_smi_increment);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedSmiSizedInt32, Ptr<CheckedSmiSizedInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedSmiSizedInt32>) -> bool = Self::call_checked_smi_sized_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedSmiTagFloat64, Ptr<CheckedSmiTagFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedSmiTagFloat64>) -> bool = Self::call_checked_smi_tag_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedSmiTagHoleyFloat64, Ptr<CheckedSmiTagHoleyFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedSmiTagHoleyFloat64>) -> bool = Self::call_checked_smi_tag_holey_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedSmiTagInt32, Ptr<CheckedSmiTagInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedSmiTagInt32>) -> bool = Self::call_checked_smi_tag_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedSmiTagIntPtr, Ptr<CheckedSmiTagIntPtr>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedSmiTagIntPtr>) -> bool = Self::call_checked_smi_tag_int_ptr);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedSmiTagUint32, Ptr<CheckedSmiTagUint32>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedSmiTagUint32>) -> bool = Self::call_checked_smi_tag_uint32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedSmiUntag, Ptr<CheckedSmiUntag>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedSmiUntag>) -> bool = Self::call_checked_smi_untag);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckedUint32ToInt32, Ptr<CheckedUint32ToInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckedUint32ToInt32>) -> bool = Self::call_checked_uint32_to_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CheckpointedJump, Ptr<CheckpointedJump>>: call(self, a: Ptr<NodeBase>, b: Ptr<CheckpointedJump>) -> bool = Self::call_checkpointed_jump);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ConsStringMap, Ptr<ConsStringMap>>: call(self, a: Ptr<NodeBase>, b: Ptr<ConsStringMap>) -> bool = Self::call_cons_string_map);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ConstantGapMove, Ptr<ConstantGapMove>>: call(self, a: Ptr<NodeBase>, b: Ptr<ConstantGapMove>) -> bool = Self::call_constant_gap_move);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Construct, Ptr<Construct>>: call(self, a: Ptr<NodeBase>, b: Ptr<Construct>) -> bool = Self::call_construct);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ConstructForwardVarargs, Ptr<ConstructForwardVarargs>>: call(self, a: Ptr<NodeBase>, b: Ptr<ConstructForwardVarargs>) -> bool = Self::call_construct_forward_varargs);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ConstructWithSpread, Ptr<ConstructWithSpread>>: call(self, a: Ptr<NodeBase>, b: Ptr<ConstructWithSpread>) -> bool = Self::call_construct_with_spread);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ConvertHoleToUndefined, Ptr<ConvertHoleToUndefined>>: call(self, a: Ptr<NodeBase>, b: Ptr<ConvertHoleToUndefined>) -> bool = Self::call_convert_hole_to_undefined);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ConvertReceiver, Ptr<ConvertReceiver>>: call(self, a: Ptr<NodeBase>, b: Ptr<ConvertReceiver>) -> bool = Self::call_convert_receiver);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CreateArrayLiteral, Ptr<CreateArrayLiteral>>: call(self, a: Ptr<NodeBase>, b: Ptr<CreateArrayLiteral>) -> bool = Self::call_create_array_literal);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CreateClosure, Ptr<CreateClosure>>: call(self, a: Ptr<NodeBase>, b: Ptr<CreateClosure>) -> bool = Self::call_create_closure);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CreateFastArrayElements, Ptr<CreateFastArrayElements>>: call(self, a: Ptr<NodeBase>, b: Ptr<CreateFastArrayElements>) -> bool = Self::call_create_fast_array_elements);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CreateFunctionContext, Ptr<CreateFunctionContext>>: call(self, a: Ptr<NodeBase>, b: Ptr<CreateFunctionContext>) -> bool = Self::call_create_function_context);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CreateObjectLiteral, Ptr<CreateObjectLiteral>>: call(self, a: Ptr<NodeBase>, b: Ptr<CreateObjectLiteral>) -> bool = Self::call_create_object_literal);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CreateRegExpLiteral, Ptr<CreateRegExpLiteral>>: call(self, a: Ptr<NodeBase>, b: Ptr<CreateRegExpLiteral>) -> bool = Self::call_create_regexp_literal);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CreateShallowArrayLiteral, Ptr<CreateShallowArrayLiteral>>: call(self, a: Ptr<NodeBase>, b: Ptr<CreateShallowArrayLiteral>) -> bool = Self::call_create_shallow_array_literal);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, CreateShallowObjectLiteral, Ptr<CreateShallowObjectLiteral>>: call(self, a: Ptr<NodeBase>, b: Ptr<CreateShallowObjectLiteral>) -> bool = Self::call_create_shallow_object_literal);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Dead, Ptr<Dead>>: call(self, a: Ptr<NodeBase>, b: Ptr<Dead>) -> bool = Self::call_dead);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, DeadValue, Ptr<DeadValue>>: call(self, a: Ptr<NodeBase>, b: Ptr<DeadValue>) -> bool = Self::call_dead_value);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, DebugBreak, Ptr<DebugBreak>>: call(self, a: Ptr<NodeBase>, b: Ptr<DebugBreak>) -> bool = Self::call_debug_break);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, DefineKeyedOwnGeneric, Ptr<DefineKeyedOwnGeneric>>: call(self, a: Ptr<NodeBase>, b: Ptr<DefineKeyedOwnGeneric>) -> bool = Self::call_define_keyed_own_generic);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, DefineNamedOwnGeneric, Ptr<DefineNamedOwnGeneric>>: call(self, a: Ptr<NodeBase>, b: Ptr<DefineNamedOwnGeneric>) -> bool = Self::call_define_named_own_generic);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, DeleteProperty, Ptr<DeleteProperty>>: call(self, a: Ptr<NodeBase>, b: Ptr<DeleteProperty>) -> bool = Self::call_delete_property);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Deopt, Ptr<Deopt>>: call(self, a: Ptr<NodeBase>, b: Ptr<Deopt>) -> bool = Self::call_deopt);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, EnsureWritableFastElements, Ptr<EnsureWritableFastElements>>: call(self, a: Ptr<NodeBase>, b: Ptr<EnsureWritableFastElements>) -> bool = Self::call_ensure_writable_fast_elements);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ExtendPropertiesBackingStore, Ptr<ExtendPropertiesBackingStore>>: call(self, a: Ptr<NodeBase>, b: Ptr<ExtendPropertiesBackingStore>) -> bool = Self::call_extend_properties_backing_store);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, FastCreateClosure, Ptr<FastCreateClosure>>: call(self, a: Ptr<NodeBase>, b: Ptr<FastCreateClosure>) -> bool = Self::call_fast_create_closure);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64Abs, Ptr<Float64Abs>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64Abs>) -> bool = Self::call_float64_abs);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64Add, Ptr<Float64Add>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64Add>) -> bool = Self::call_float64_add);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64Compare, Ptr<Float64Compare>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64Compare>) -> bool = Self::call_float64_compare);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64Constant, Ptr<Float64Constant>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64Constant>) -> bool = Self::call_float64_constant);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64CountLeadingZeros, Ptr<Float64CountLeadingZeros>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64CountLeadingZeros>) -> bool = Self::call_float64_count_leading_zeros);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64Divide, Ptr<Float64Divide>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64Divide>) -> bool = Self::call_float64_divide);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64Exponentiate, Ptr<Float64Exponentiate>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64Exponentiate>) -> bool = Self::call_float64_exponentiate);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64Ieee754Binary, Ptr<Float64Ieee754Binary>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64Ieee754Binary>) -> bool = Self::call_float64_ieee754_binary);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64Ieee754Unary, Ptr<Float64Ieee754Unary>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64Ieee754Unary>) -> bool = Self::call_float64_ieee754_unary);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64Max, Ptr<Float64Max>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64Max>) -> bool = Self::call_float64_max);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64Min, Ptr<Float64Min>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64Min>) -> bool = Self::call_float64_min);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64Modulus, Ptr<Float64Modulus>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64Modulus>) -> bool = Self::call_float64_modulus);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64Multiply, Ptr<Float64Multiply>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64Multiply>) -> bool = Self::call_float64_multiply);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64Negate, Ptr<Float64Negate>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64Negate>) -> bool = Self::call_float64_negate);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64Round, Ptr<Float64Round>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64Round>) -> bool = Self::call_float64_round);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64RoundToFloat32, Ptr<Float64RoundToFloat32>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64RoundToFloat32>) -> bool = Self::call_float64_round_to_float32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64SameValue, Ptr<Float64SameValue>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64SameValue>) -> bool = Self::call_float64_same_value);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64SpeculateSafeAdd, Ptr<Float64SpeculateSafeAdd>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64SpeculateSafeAdd>) -> bool = Self::call_float64_speculate_safe_add);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64Sqrt, Ptr<Float64Sqrt>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64Sqrt>) -> bool = Self::call_float64_sqrt);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64Subtract, Ptr<Float64Subtract>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64Subtract>) -> bool = Self::call_float64_subtract);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64ToBoolean, Ptr<Float64ToBoolean>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64ToBoolean>) -> bool = Self::call_float64_to_boolean);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64ToSilencedFloat64, Ptr<Float64ToSilencedFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64ToSilencedFloat64>) -> bool = Self::call_float64_to_silenced_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64ToString, Ptr<Float64ToString>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64ToString>) -> bool = Self::call_float64_to_string);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64ToTagged, Ptr<Float64ToTagged>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64ToTagged>) -> bool = Self::call_float64_to_tagged);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Float64ToUint8Clamped, Ptr<Float64ToUint8Clamped>>: call(self, a: Ptr<NodeBase>, b: Ptr<Float64ToUint8Clamped>) -> bool = Self::call_float64_to_uint8_clamped);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ForInNext, Ptr<ForInNext>>: call(self, a: Ptr<NodeBase>, b: Ptr<ForInNext>) -> bool = Self::call_for_in_next);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ForInPrepare, Ptr<ForInPrepare>>: call(self, a: Ptr<NodeBase>, b: Ptr<ForInPrepare>) -> bool = Self::call_for_in_prepare);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, FulfillPromise, Ptr<FulfillPromise>>: call(self, a: Ptr<NodeBase>, b: Ptr<FulfillPromise>) -> bool = Self::call_fulfill_promise);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, FunctionEntryStackCheck, Ptr<FunctionEntryStackCheck>>: call(self, a: Ptr<NodeBase>, b: Ptr<FunctionEntryStackCheck>) -> bool = Self::call_function_entry_stack_check);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GapMove, Ptr<GapMove>>: call(self, a: Ptr<NodeBase>, b: Ptr<GapMove>) -> bool = Self::call_gap_move);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GeneratorRestoreRegister, Ptr<GeneratorRestoreRegister>>: call(self, a: Ptr<NodeBase>, b: Ptr<GeneratorRestoreRegister>) -> bool = Self::call_generator_restore_register);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GeneratorStore, Ptr<GeneratorStore>>: call(self, a: Ptr<NodeBase>, b: Ptr<GeneratorStore>) -> bool = Self::call_generator_store);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericAdd, Ptr<GenericAdd>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericAdd>) -> bool = Self::call_generic_add);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericBitwiseAnd, Ptr<GenericBitwiseAnd>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericBitwiseAnd>) -> bool = Self::call_generic_bitwise_and);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericBitwiseNot, Ptr<GenericBitwiseNot>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericBitwiseNot>) -> bool = Self::call_generic_bitwise_not);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericBitwiseOr, Ptr<GenericBitwiseOr>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericBitwiseOr>) -> bool = Self::call_generic_bitwise_or);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericBitwiseXor, Ptr<GenericBitwiseXor>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericBitwiseXor>) -> bool = Self::call_generic_bitwise_xor);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericDecrement, Ptr<GenericDecrement>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericDecrement>) -> bool = Self::call_generic_decrement);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericDivide, Ptr<GenericDivide>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericDivide>) -> bool = Self::call_generic_divide);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericEqual, Ptr<GenericEqual>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericEqual>) -> bool = Self::call_generic_equal);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericExponentiate, Ptr<GenericExponentiate>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericExponentiate>) -> bool = Self::call_generic_exponentiate);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericGreaterThan, Ptr<GenericGreaterThan>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericGreaterThan>) -> bool = Self::call_generic_greater_than);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericGreaterThanOrEqual, Ptr<GenericGreaterThanOrEqual>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericGreaterThanOrEqual>) -> bool = Self::call_generic_greater_than_or_equal);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericIncrement, Ptr<GenericIncrement>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericIncrement>) -> bool = Self::call_generic_increment);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericLessThan, Ptr<GenericLessThan>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericLessThan>) -> bool = Self::call_generic_less_than);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericLessThanOrEqual, Ptr<GenericLessThanOrEqual>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericLessThanOrEqual>) -> bool = Self::call_generic_less_than_or_equal);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericModulus, Ptr<GenericModulus>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericModulus>) -> bool = Self::call_generic_modulus);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericMultiply, Ptr<GenericMultiply>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericMultiply>) -> bool = Self::call_generic_multiply);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericNegate, Ptr<GenericNegate>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericNegate>) -> bool = Self::call_generic_negate);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericShiftLeft, Ptr<GenericShiftLeft>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericShiftLeft>) -> bool = Self::call_generic_shift_left);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericShiftRight, Ptr<GenericShiftRight>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericShiftRight>) -> bool = Self::call_generic_shift_right);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericShiftRightLogical, Ptr<GenericShiftRightLogical>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericShiftRightLogical>) -> bool = Self::call_generic_shift_right_logical);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericStrictEqual, Ptr<GenericStrictEqual>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericStrictEqual>) -> bool = Self::call_generic_strict_equal);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GenericSubtract, Ptr<GenericSubtract>>: call(self, a: Ptr<NodeBase>, b: Ptr<GenericSubtract>) -> bool = Self::call_generic_subtract);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GetContinuationPreservedEmbedderData, Ptr<GetContinuationPreservedEmbedderData>>: call(self, a: Ptr<NodeBase>, b: Ptr<GetContinuationPreservedEmbedderData>) -> bool = Self::call_get_continuation_preserved_embedder_data);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GetIterator, Ptr<GetIterator>>: call(self, a: Ptr<NodeBase>, b: Ptr<GetIterator>) -> bool = Self::call_get_iterator);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GetKeyedGeneric, Ptr<GetKeyedGeneric>>: call(self, a: Ptr<NodeBase>, b: Ptr<GetKeyedGeneric>) -> bool = Self::call_get_keyed_generic);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GetSecondReturnedValue, Ptr<GetSecondReturnedValue>>: call(self, a: Ptr<NodeBase>, b: Ptr<GetSecondReturnedValue>) -> bool = Self::call_get_second_returned_value);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, GetTemplateObject, Ptr<GetTemplateObject>>: call(self, a: Ptr<NodeBase>, b: Ptr<GetTemplateObject>) -> bool = Self::call_get_template_object);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, HandleNoHeapWritesInterrupt, Ptr<HandleNoHeapWritesInterrupt>>: call(self, a: Ptr<NodeBase>, b: Ptr<HandleNoHeapWritesInterrupt>) -> bool = Self::call_handle_no_heap_writes_interrupt);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, HasInPrototypeChain, Ptr<HasInPrototypeChain>>: call(self, a: Ptr<NodeBase>, b: Ptr<HasInPrototypeChain>) -> bool = Self::call_has_in_prototype_chain);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, HeapConstant, Ptr<HeapConstant>>: call(self, a: Ptr<NodeBase>, b: Ptr<HeapConstant>) -> bool = Self::call_heap_constant);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, HoleyFloat64Constant, Ptr<HoleyFloat64Constant>>: call(self, a: Ptr<NodeBase>, b: Ptr<HoleyFloat64Constant>) -> bool = Self::call_holey_float64_constant);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, HoleyFloat64IsUndefinedOrHole, Ptr<HoleyFloat64IsUndefinedOrHole>>: call(self, a: Ptr<NodeBase>, b: Ptr<HoleyFloat64IsUndefinedOrHole>) -> bool = Self::call_holey_float64_is_undefined_or_hole);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, HoleyFloat64ToTagged, Ptr<HoleyFloat64ToTagged>>: call(self, a: Ptr<NodeBase>, b: Ptr<HoleyFloat64ToTagged>) -> bool = Self::call_holey_float64_to_tagged);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Identity, Ptr<Identity>>: call(self, a: Ptr<NodeBase>, b: Ptr<Identity>) -> bool = Self::call_identity);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, InitialValue, Ptr<InitialValue>>: call(self, a: Ptr<NodeBase>, b: Ptr<InitialValue>) -> bool = Self::call_initial_value);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, InlinedAllocation, Ptr<InlinedAllocation>>: call(self, a: Ptr<NodeBase>, b: Ptr<InlinedAllocation>) -> bool = Self::call_inlined_allocation);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32AbsWithOverflow, Ptr<Int32AbsWithOverflow>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32AbsWithOverflow>) -> bool = Self::call_int32_abs_with_overflow);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32Add, Ptr<Int32Add>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32Add>) -> bool = Self::call_int32_add);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32AddWithOverflow, Ptr<Int32AddWithOverflow>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32AddWithOverflow>) -> bool = Self::call_int32_add_with_overflow);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32BitwiseAnd, Ptr<Int32BitwiseAnd>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32BitwiseAnd>) -> bool = Self::call_int32_bitwise_and);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32BitwiseNot, Ptr<Int32BitwiseNot>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32BitwiseNot>) -> bool = Self::call_int32_bitwise_not);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32BitwiseOr, Ptr<Int32BitwiseOr>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32BitwiseOr>) -> bool = Self::call_int32_bitwise_or);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32BitwiseXor, Ptr<Int32BitwiseXor>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32BitwiseXor>) -> bool = Self::call_int32_bitwise_xor);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32Compare, Ptr<Int32Compare>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32Compare>) -> bool = Self::call_int32_compare);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32Constant, Ptr<Int32Constant>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32Constant>) -> bool = Self::call_int32_constant);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32CountLeadingZeros, Ptr<Int32CountLeadingZeros>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32CountLeadingZeros>) -> bool = Self::call_int32_count_leading_zeros);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32Decrement, Ptr<Int32Decrement>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32Decrement>) -> bool = Self::call_int32_decrement);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32DecrementWithOverflow, Ptr<Int32DecrementWithOverflow>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32DecrementWithOverflow>) -> bool = Self::call_int32_decrement_with_overflow);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32Divide, Ptr<Int32Divide>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32Divide>) -> bool = Self::call_int32_divide);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32DivideWithOverflow, Ptr<Int32DivideWithOverflow>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32DivideWithOverflow>) -> bool = Self::call_int32_divide_with_overflow);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32Increment, Ptr<Int32Increment>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32Increment>) -> bool = Self::call_int32_increment);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32IncrementWithOverflow, Ptr<Int32IncrementWithOverflow>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32IncrementWithOverflow>) -> bool = Self::call_int32_increment_with_overflow);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32ModulusWithOverflow, Ptr<Int32ModulusWithOverflow>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32ModulusWithOverflow>) -> bool = Self::call_int32_modulus_with_overflow);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32Multiply, Ptr<Int32Multiply>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32Multiply>) -> bool = Self::call_int32_multiply);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32MultiplyOverflownBits, Ptr<Int32MultiplyOverflownBits>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32MultiplyOverflownBits>) -> bool = Self::call_int32_multiply_overflown_bits);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32MultiplyWithOverflow, Ptr<Int32MultiplyWithOverflow>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32MultiplyWithOverflow>) -> bool = Self::call_int32_multiply_with_overflow);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32NegateWithOverflow, Ptr<Int32NegateWithOverflow>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32NegateWithOverflow>) -> bool = Self::call_int32_negate_with_overflow);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32ShiftLeft, Ptr<Int32ShiftLeft>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32ShiftLeft>) -> bool = Self::call_int32_shift_left);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32ShiftRight, Ptr<Int32ShiftRight>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32ShiftRight>) -> bool = Self::call_int32_shift_right);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32ShiftRightLogical, Ptr<Int32ShiftRightLogical>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32ShiftRightLogical>) -> bool = Self::call_int32_shift_right_logical);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32Subtract, Ptr<Int32Subtract>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32Subtract>) -> bool = Self::call_int32_subtract);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32SubtractWithOverflow, Ptr<Int32SubtractWithOverflow>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32SubtractWithOverflow>) -> bool = Self::call_int32_subtract_with_overflow);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32ToBoolean, Ptr<Int32ToBoolean>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32ToBoolean>) -> bool = Self::call_int32_to_boolean);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32ToNumber, Ptr<Int32ToNumber>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32ToNumber>) -> bool = Self::call_int32_to_number);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32ToString, Ptr<Int32ToString>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32ToString>) -> bool = Self::call_int32_to_string);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Int32ToUint8Clamped, Ptr<Int32ToUint8Clamped>>: call(self, a: Ptr<NodeBase>, b: Ptr<Int32ToUint8Clamped>) -> bool = Self::call_int32_to_uint8_clamped);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, IntPtrConstant, Ptr<IntPtrConstant>>: call(self, a: Ptr<NodeBase>, b: Ptr<IntPtrConstant>) -> bool = Self::call_int_ptr_constant);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, IntPtrToBoolean, Ptr<IntPtrToBoolean>>: call(self, a: Ptr<NodeBase>, b: Ptr<IntPtrToBoolean>) -> bool = Self::call_int_ptr_to_boolean);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, IntPtrToNumber, Ptr<IntPtrToNumber>>: call(self, a: Ptr<NodeBase>, b: Ptr<IntPtrToNumber>) -> bool = Self::call_int_ptr_to_number);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Jump, Ptr<Jump>>: call(self, a: Ptr<NodeBase>, b: Ptr<Jump>) -> bool = Self::call_jump);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, JumpLoop, Ptr<JumpLoop>>: call(self, a: Ptr<NodeBase>, b: Ptr<JumpLoop>) -> bool = Self::call_jump_loop);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadContextSlot, Ptr<LoadContextSlot>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadContextSlot>) -> bool = Self::call_load_context_slot);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadContextSlotNoCells, Ptr<LoadContextSlotNoCells>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadContextSlotNoCells>) -> bool = Self::call_load_context_slot_no_cells);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadDataViewByteLength, Ptr<LoadDataViewByteLength>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadDataViewByteLength>) -> bool = Self::call_load_data_view_byte_length);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadDataViewDataPointer, Ptr<LoadDataViewDataPointer>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadDataViewDataPointer>) -> bool = Self::call_load_data_view_data_pointer);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadDictionaryField, Ptr<LoadDictionaryField>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadDictionaryField>) -> bool = Self::call_load_dictionary_field);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadDoubleConstantTypedArrayElement, Ptr<LoadDoubleConstantTypedArrayElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadDoubleConstantTypedArrayElement>) -> bool = Self::call_load_double_constant_typed_array_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadDoubleDataViewElement, Ptr<LoadDoubleDataViewElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadDoubleDataViewElement>) -> bool = Self::call_load_double_data_view_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadDoubleTypedArrayElement, Ptr<LoadDoubleTypedArrayElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadDoubleTypedArrayElement>) -> bool = Self::call_load_double_typed_array_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadEnumCacheLength, Ptr<LoadEnumCacheLength>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadEnumCacheLength>) -> bool = Self::call_load_enum_cache_length);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadFixedArrayElement, Ptr<LoadFixedArrayElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadFixedArrayElement>) -> bool = Self::call_load_fixed_array_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadFixedDoubleArrayElement, Ptr<LoadFixedDoubleArrayElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadFixedDoubleArrayElement>) -> bool = Self::call_load_fixed_double_array_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadFloat64, Ptr<LoadFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadFloat64>) -> bool = Self::call_load_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadGlobal, Ptr<LoadGlobal>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadGlobal>) -> bool = Self::call_load_global);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadHoleyFixedDoubleArrayElement, Ptr<LoadHoleyFixedDoubleArrayElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadHoleyFixedDoubleArrayElement>) -> bool = Self::call_load_holey_fixed_double_array_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadInt32, Ptr<LoadInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadInt32>) -> bool = Self::call_load_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadInt32DataViewElement, Ptr<LoadInt32DataViewElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadInt32DataViewElement>) -> bool = Self::call_load_int32_data_view_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadNamedFromSuperGeneric, Ptr<LoadNamedFromSuperGeneric>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadNamedFromSuperGeneric>) -> bool = Self::call_load_named_from_super_generic);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadNamedGeneric, Ptr<LoadNamedGeneric>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadNamedGeneric>) -> bool = Self::call_load_named_generic);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadSignedIntConstantTypedArrayElement, Ptr<LoadSignedIntConstantTypedArrayElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadSignedIntConstantTypedArrayElement>) -> bool = Self::call_load_signed_int_constant_typed_array_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadSignedIntTypedArrayElement, Ptr<LoadSignedIntTypedArrayElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadSignedIntTypedArrayElement>) -> bool = Self::call_load_signed_int_typed_array_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadTaggedField, Ptr<LoadTaggedField>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadTaggedField>) -> bool = Self::call_load_tagged_field);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadTaggedFieldByFieldIndex, Ptr<LoadTaggedFieldByFieldIndex>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadTaggedFieldByFieldIndex>) -> bool = Self::call_load_tagged_field_by_field_index);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadTypedArrayLength, Ptr<LoadTypedArrayLength>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadTypedArrayLength>) -> bool = Self::call_load_typed_array_length);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadUint32DataViewElement, Ptr<LoadUint32DataViewElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadUint32DataViewElement>) -> bool = Self::call_load_uint32_data_view_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadUnsignedIntConstantTypedArrayElement, Ptr<LoadUnsignedIntConstantTypedArrayElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadUnsignedIntConstantTypedArrayElement>) -> bool = Self::call_load_unsigned_int_constant_typed_array_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LoadUnsignedIntTypedArrayElement, Ptr<LoadUnsignedIntTypedArrayElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<LoadUnsignedIntTypedArrayElement>) -> bool = Self::call_load_unsigned_int_typed_array_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, LogicalNot, Ptr<LogicalNot>>: call(self, a: Ptr<NodeBase>, b: Ptr<LogicalNot>) -> bool = Self::call_logical_not);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, MajorGCForCompilerTesting, Ptr<MajorGCForCompilerTesting>>: call(self, a: Ptr<NodeBase>, b: Ptr<MajorGCForCompilerTesting>) -> bool = Self::call_major_gc_for_compiler_testing);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, MapPrototypeGet, Ptr<MapPrototypeGet>>: call(self, a: Ptr<NodeBase>, b: Ptr<MapPrototypeGet>) -> bool = Self::call_map_prototype_get);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, MapPrototypeGetInt32Key, Ptr<MapPrototypeGetInt32Key>>: call(self, a: Ptr<NodeBase>, b: Ptr<MapPrototypeGetInt32Key>) -> bool = Self::call_map_prototype_get_int32_key);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, MaybeGrowFastElements, Ptr<MaybeGrowFastElements>>: call(self, a: Ptr<NodeBase>, b: Ptr<MaybeGrowFastElements>) -> bool = Self::call_maybe_grow_fast_elements);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, MigrateMapIfNeeded, Ptr<MigrateMapIfNeeded>>: call(self, a: Ptr<NodeBase>, b: Ptr<MigrateMapIfNeeded>) -> bool = Self::call_migrate_map_if_needed);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, NewConsString, Ptr<NewConsString>>: call(self, a: Ptr<NodeBase>, b: Ptr<NewConsString>) -> bool = Self::call_new_cons_string);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, NumberToString, Ptr<NumberToString>>: call(self, a: Ptr<NodeBase>, b: Ptr<NumberToString>) -> bool = Self::call_number_to_string);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ObjectIsArray, Ptr<ObjectIsArray>>: call(self, a: Ptr<NodeBase>, b: Ptr<ObjectIsArray>) -> bool = Self::call_object_is_array);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Phi, Ptr<Phi>>: call(self, a: Ptr<NodeBase>, b: Ptr<Phi>) -> bool = Self::call_phi);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ProcessWasmArgument, Ptr<ProcessWasmArgument>>: call(self, a: Ptr<NodeBase>, b: Ptr<ProcessWasmArgument>) -> bool = Self::call_process_wasm_argument);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ReduceInterruptBudgetForLoop, Ptr<ReduceInterruptBudgetForLoop>>: call(self, a: Ptr<NodeBase>, b: Ptr<ReduceInterruptBudgetForLoop>) -> bool = Self::call_reduce_interrupt_budget_for_loop);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ReduceInterruptBudgetForReturn, Ptr<ReduceInterruptBudgetForReturn>>: call(self, a: Ptr<NodeBase>, b: Ptr<ReduceInterruptBudgetForReturn>) -> bool = Self::call_reduce_interrupt_budget_for_return);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, RegisterInput, Ptr<RegisterInput>>: call(self, a: Ptr<NodeBase>, b: Ptr<RegisterInput>) -> bool = Self::call_register_input);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, RestLength, Ptr<RestLength>>: call(self, a: Ptr<NodeBase>, b: Ptr<RestLength>) -> bool = Self::call_rest_length);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Retain, Ptr<Retain>>: call(self, a: Ptr<NodeBase>, b: Ptr<Retain>) -> bool = Self::call_retain);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Return, Ptr<Return>>: call(self, a: Ptr<NodeBase>, b: Ptr<Return>) -> bool = Self::call_return);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ReturnedValue, Ptr<ReturnedValue>>: call(self, a: Ptr<NodeBase>, b: Ptr<ReturnedValue>) -> bool = Self::call_returned_value);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, RootConstant, Ptr<RootConstant>>: call(self, a: Ptr<NodeBase>, b: Ptr<RootConstant>) -> bool = Self::call_root_constant);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, SetContinuationPreservedEmbedderData, Ptr<SetContinuationPreservedEmbedderData>>: call(self, a: Ptr<NodeBase>, b: Ptr<SetContinuationPreservedEmbedderData>) -> bool = Self::call_set_continuation_preserved_embedder_data);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, SetKeyedGeneric, Ptr<SetKeyedGeneric>>: call(self, a: Ptr<NodeBase>, b: Ptr<SetKeyedGeneric>) -> bool = Self::call_set_keyed_generic);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, SetNamedGeneric, Ptr<SetNamedGeneric>>: call(self, a: Ptr<NodeBase>, b: Ptr<SetNamedGeneric>) -> bool = Self::call_set_named_generic);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, SetPendingMessage, Ptr<SetPendingMessage>>: call(self, a: Ptr<NodeBase>, b: Ptr<SetPendingMessage>) -> bool = Self::call_set_pending_message);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, SetPrototypeHas, Ptr<SetPrototypeHas>>: call(self, a: Ptr<NodeBase>, b: Ptr<SetPrototypeHas>) -> bool = Self::call_set_prototype_has);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, SmiConstant, Ptr<SmiConstant>>: call(self, a: Ptr<NodeBase>, b: Ptr<SmiConstant>) -> bool = Self::call_smi_constant);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, SmiToString, Ptr<SmiToString>>: call(self, a: Ptr<NodeBase>, b: Ptr<SmiToString>) -> bool = Self::call_smi_to_string);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreContextSlotWithWriteBarrier, Ptr<StoreContextSlotWithWriteBarrier>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreContextSlotWithWriteBarrier>) -> bool = Self::call_store_context_slot_with_write_barrier);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreDoubleConstantTypedArrayElement, Ptr<StoreDoubleConstantTypedArrayElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreDoubleConstantTypedArrayElement>) -> bool = Self::call_store_double_constant_typed_array_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreDoubleDataViewElement, Ptr<StoreDoubleDataViewElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreDoubleDataViewElement>) -> bool = Self::call_store_double_data_view_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreDoubleTypedArrayElement, Ptr<StoreDoubleTypedArrayElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreDoubleTypedArrayElement>) -> bool = Self::call_store_double_typed_array_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreFixedArrayElementNoWriteBarrier, Ptr<StoreFixedArrayElementNoWriteBarrier>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreFixedArrayElementNoWriteBarrier>) -> bool = Self::call_store_fixed_array_element_no_write_barrier);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreFixedArrayElementWithWriteBarrier, Ptr<StoreFixedArrayElementWithWriteBarrier>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreFixedArrayElementWithWriteBarrier>) -> bool = Self::call_store_fixed_array_element_with_write_barrier);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreFixedDoubleArrayElement, Ptr<StoreFixedDoubleArrayElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreFixedDoubleArrayElement>) -> bool = Self::call_store_fixed_double_array_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreFixedDoubleArrayHole, Ptr<StoreFixedDoubleArrayHole>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreFixedDoubleArrayHole>) -> bool = Self::call_store_fixed_double_array_hole);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreFixedHoleyDoubleArrayElement, Ptr<StoreFixedHoleyDoubleArrayElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreFixedHoleyDoubleArrayElement>) -> bool = Self::call_store_fixed_holey_double_array_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreFloat64, Ptr<StoreFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreFloat64>) -> bool = Self::call_store_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreFloat64ContextCell, Ptr<StoreFloat64ContextCell>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreFloat64ContextCell>) -> bool = Self::call_store_float64_context_cell);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreGlobal, Ptr<StoreGlobal>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreGlobal>) -> bool = Self::call_store_global);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreInArrayLiteralGeneric, Ptr<StoreInArrayLiteralGeneric>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreInArrayLiteralGeneric>) -> bool = Self::call_store_in_array_literal_generic);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreInt32, Ptr<StoreInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreInt32>) -> bool = Self::call_store_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreInt32ContextCell, Ptr<StoreInt32ContextCell>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreInt32ContextCell>) -> bool = Self::call_store_int32_context_cell);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreInt32DataViewElement, Ptr<StoreInt32DataViewElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreInt32DataViewElement>) -> bool = Self::call_store_int32_data_view_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreIntConstantTypedArrayElement, Ptr<StoreIntConstantTypedArrayElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreIntConstantTypedArrayElement>) -> bool = Self::call_store_int_constant_typed_array_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreIntTypedArrayElement, Ptr<StoreIntTypedArrayElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreIntTypedArrayElement>) -> bool = Self::call_store_int_typed_array_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreMap, Ptr<StoreMap>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreMap>) -> bool = Self::call_store_map);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreSmiContextCell, Ptr<StoreSmiContextCell>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreSmiContextCell>) -> bool = Self::call_store_smi_context_cell);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreTaggedFieldNoWriteBarrier, Ptr<StoreTaggedFieldNoWriteBarrier>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreTaggedFieldNoWriteBarrier>) -> bool = Self::call_store_tagged_field_no_write_barrier);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreTaggedFieldWithWriteBarrier, Ptr<StoreTaggedFieldWithWriteBarrier>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreTaggedFieldWithWriteBarrier>) -> bool = Self::call_store_tagged_field_with_write_barrier);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StoreTrustedPointerFieldWithWriteBarrier, Ptr<StoreTrustedPointerFieldWithWriteBarrier>>: call(self, a: Ptr<NodeBase>, b: Ptr<StoreTrustedPointerFieldWithWriteBarrier>) -> bool = Self::call_store_trusted_pointer_field_with_write_barrier);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StringAt, Ptr<StringAt>>: call(self, a: Ptr<NodeBase>, b: Ptr<StringAt>) -> bool = Self::call_string_at);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StringConcat, Ptr<StringConcat>>: call(self, a: Ptr<NodeBase>, b: Ptr<StringConcat>) -> bool = Self::call_string_concat);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StringEqual, Ptr<StringEqual>>: call(self, a: Ptr<NodeBase>, b: Ptr<StringEqual>) -> bool = Self::call_string_equal);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StringIndexOf, Ptr<StringIndexOf>>: call(self, a: Ptr<NodeBase>, b: Ptr<StringIndexOf>) -> bool = Self::call_string_index_of);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StringLength, Ptr<StringLength>>: call(self, a: Ptr<NodeBase>, b: Ptr<StringLength>) -> bool = Self::call_string_length);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StringLocaleCompareIntl, Ptr<StringLocaleCompareIntl>>: call(self, a: Ptr<NodeBase>, b: Ptr<StringLocaleCompareIntl>) -> bool = Self::call_string_locale_compare_intl);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StringSlice, Ptr<StringSlice>>: call(self, a: Ptr<NodeBase>, b: Ptr<StringSlice>) -> bool = Self::call_string_slice);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, StringSubstring, Ptr<StringSubstring>>: call(self, a: Ptr<NodeBase>, b: Ptr<StringSubstring>) -> bool = Self::call_string_substring);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Switch, Ptr<Switch>>: call(self, a: Ptr<NodeBase>, b: Ptr<Switch>) -> bool = Self::call_switch);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TaggedCountLeadingZeros, Ptr<TaggedCountLeadingZeros>>: call(self, a: Ptr<NodeBase>, b: Ptr<TaggedCountLeadingZeros>) -> bool = Self::call_tagged_count_leading_zeros);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TaggedEqual, Ptr<TaggedEqual>>: call(self, a: Ptr<NodeBase>, b: Ptr<TaggedEqual>) -> bool = Self::call_tagged_equal);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TaggedIndexConstant, Ptr<TaggedIndexConstant>>: call(self, a: Ptr<NodeBase>, b: Ptr<TaggedIndexConstant>) -> bool = Self::call_tagged_index_constant);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TaggedNotEqual, Ptr<TaggedNotEqual>>: call(self, a: Ptr<NodeBase>, b: Ptr<TaggedNotEqual>) -> bool = Self::call_tagged_not_equal);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TestInstanceOf, Ptr<TestInstanceOf>>: call(self, a: Ptr<NodeBase>, b: Ptr<TestInstanceOf>) -> bool = Self::call_test_instance_of);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TestTypeOf, Ptr<TestTypeOf>>: call(self, a: Ptr<NodeBase>, b: Ptr<TestTypeOf>) -> bool = Self::call_test_type_of);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TestUndetectable, Ptr<TestUndetectable>>: call(self, a: Ptr<NodeBase>, b: Ptr<TestUndetectable>) -> bool = Self::call_test_undetectable);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Throw, Ptr<Throw>>: call(self, a: Ptr<NodeBase>, b: Ptr<Throw>) -> bool = Self::call_throw);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ThrowIfNotCallable, Ptr<ThrowIfNotCallable>>: call(self, a: Ptr<NodeBase>, b: Ptr<ThrowIfNotCallable>) -> bool = Self::call_throw_if_not_callable);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ThrowIfNotSuperConstructor, Ptr<ThrowIfNotSuperConstructor>>: call(self, a: Ptr<NodeBase>, b: Ptr<ThrowIfNotSuperConstructor>) -> bool = Self::call_throw_if_not_super_constructor);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ThrowReferenceErrorIfTdzHole, Ptr<ThrowReferenceErrorIfTdzHole>>: call(self, a: Ptr<NodeBase>, b: Ptr<ThrowReferenceErrorIfTdzHole>) -> bool = Self::call_throw_reference_error_if_tdz_hole);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ThrowSuperAlreadyCalledIfNotTdzHole, Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>>: call(self, a: Ptr<NodeBase>, b: Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>) -> bool = Self::call_throw_super_already_called_if_not_tdz_hole);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ThrowSuperNotCalledIfTdzHole, Ptr<ThrowSuperNotCalledIfTdzHole>>: call(self, a: Ptr<NodeBase>, b: Ptr<ThrowSuperNotCalledIfTdzHole>) -> bool = Self::call_throw_super_not_called_if_tdz_hole);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ToBoolean, Ptr<ToBoolean>>: call(self, a: Ptr<NodeBase>, b: Ptr<ToBoolean>) -> bool = Self::call_to_boolean);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ToBooleanLogicalNot, Ptr<ToBooleanLogicalNot>>: call(self, a: Ptr<NodeBase>, b: Ptr<ToBooleanLogicalNot>) -> bool = Self::call_to_boolean_logical_not);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ToName, Ptr<ToName>>: call(self, a: Ptr<NodeBase>, b: Ptr<ToName>) -> bool = Self::call_to_name);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ToNumberOrNumeric, Ptr<ToNumberOrNumeric>>: call(self, a: Ptr<NodeBase>, b: Ptr<ToNumberOrNumeric>) -> bool = Self::call_to_number_or_numeric);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ToObject, Ptr<ToObject>>: call(self, a: Ptr<NodeBase>, b: Ptr<ToObject>) -> bool = Self::call_to_object);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, ToString, Ptr<ToString>>: call(self, a: Ptr<NodeBase>, b: Ptr<ToString>) -> bool = Self::call_to_string);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TransitionAndStoreArrayElement, Ptr<TransitionAndStoreArrayElement>>: call(self, a: Ptr<NodeBase>, b: Ptr<TransitionAndStoreArrayElement>) -> bool = Self::call_transition_and_store_array_element);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TransitionElementsKind, Ptr<TransitionElementsKind>>: call(self, a: Ptr<NodeBase>, b: Ptr<TransitionElementsKind>) -> bool = Self::call_transition_elements_kind);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TransitionElementsKindOrCheckMap, Ptr<TransitionElementsKindOrCheckMap>>: call(self, a: Ptr<NodeBase>, b: Ptr<TransitionElementsKindOrCheckMap>) -> bool = Self::call_transition_elements_kind_or_check_map);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Trap, Ptr<Trap>>: call(self, a: Ptr<NodeBase>, b: Ptr<Trap>) -> bool = Self::call_trap);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TruncateCheckedNumberAsSafeIntToInt32, Ptr<TruncateCheckedNumberAsSafeIntToInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<TruncateCheckedNumberAsSafeIntToInt32>) -> bool = Self::call_truncate_checked_number_as_safe_int_to_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TruncateCheckedNumberOrOddballToInt32, Ptr<TruncateCheckedNumberOrOddballToInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<TruncateCheckedNumberOrOddballToInt32>) -> bool = Self::call_truncate_checked_number_or_oddball_to_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TruncateFloat64AsSafeIntToInt32, Ptr<TruncateFloat64AsSafeIntToInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<TruncateFloat64AsSafeIntToInt32>) -> bool = Self::call_truncate_float64_as_safe_int_to_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TruncateFloat64ToInt32, Ptr<TruncateFloat64ToInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<TruncateFloat64ToInt32>) -> bool = Self::call_truncate_float64_to_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TruncateHoleyFloat64AsSafeIntToInt32, Ptr<TruncateHoleyFloat64AsSafeIntToInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<TruncateHoleyFloat64AsSafeIntToInt32>) -> bool = Self::call_truncate_holey_float64_as_safe_int_to_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TruncateHoleyFloat64ToInt32, Ptr<TruncateHoleyFloat64ToInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<TruncateHoleyFloat64ToInt32>) -> bool = Self::call_truncate_holey_float64_to_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TruncateUint32ToInt32, Ptr<TruncateUint32ToInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<TruncateUint32ToInt32>) -> bool = Self::call_truncate_uint32_to_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TruncateUnsafeNumberAsSafeIntToInt32, Ptr<TruncateUnsafeNumberAsSafeIntToInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<TruncateUnsafeNumberAsSafeIntToInt32>) -> bool = Self::call_truncate_unsafe_number_as_safe_int_to_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TruncateUnsafeNumberOrOddballToInt32, Ptr<TruncateUnsafeNumberOrOddballToInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<TruncateUnsafeNumberOrOddballToInt32>) -> bool = Self::call_truncate_unsafe_number_or_oddball_to_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TrustedConstant, Ptr<TrustedConstant>>: call(self, a: Ptr<NodeBase>, b: Ptr<TrustedConstant>) -> bool = Self::call_trusted_constant);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, TurbofanStaticAssert, Ptr<TurbofanStaticAssert>>: call(self, a: Ptr<NodeBase>, b: Ptr<TurbofanStaticAssert>) -> bool = Self::call_turbofan_static_assert);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Uint32Constant, Ptr<Uint32Constant>>: call(self, a: Ptr<NodeBase>, b: Ptr<Uint32Constant>) -> bool = Self::call_uint32_constant);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Uint32ToNumber, Ptr<Uint32ToNumber>>: call(self, a: Ptr<NodeBase>, b: Ptr<Uint32ToNumber>) -> bool = Self::call_uint32_to_number);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, Uint32ToUint8Clamped, Ptr<Uint32ToUint8Clamped>>: call(self, a: Ptr<NodeBase>, b: Ptr<Uint32ToUint8Clamped>) -> bool = Self::call_uint32_to_uint8_clamped);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, UnsafeFloat64ToHoleyFloat64, Ptr<UnsafeFloat64ToHoleyFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<UnsafeFloat64ToHoleyFloat64>) -> bool = Self::call_unsafe_float64_to_holey_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, UnsafeFloat64ToInt32, Ptr<UnsafeFloat64ToInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<UnsafeFloat64ToInt32>) -> bool = Self::call_unsafe_float64_to_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, UnsafeHoleyFloat64ToFloat64, Ptr<UnsafeHoleyFloat64ToFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<UnsafeHoleyFloat64ToFloat64>) -> bool = Self::call_unsafe_holey_float64_to_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, UnsafeHoleyFloat64ToInt32, Ptr<UnsafeHoleyFloat64ToInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<UnsafeHoleyFloat64ToInt32>) -> bool = Self::call_unsafe_holey_float64_to_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, UnsafeInt32ToUint32, Ptr<UnsafeInt32ToUint32>>: call(self, a: Ptr<NodeBase>, b: Ptr<UnsafeInt32ToUint32>) -> bool = Self::call_unsafe_int32_to_uint32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, UnsafeNumberOrOddballToFloat64, Ptr<UnsafeNumberOrOddballToFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<UnsafeNumberOrOddballToFloat64>) -> bool = Self::call_unsafe_number_or_oddball_to_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, UnsafeNumberOrOddballToHoleyFloat64, Ptr<UnsafeNumberOrOddballToHoleyFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<UnsafeNumberOrOddballToHoleyFloat64>) -> bool = Self::call_unsafe_number_or_oddball_to_holey_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, UnsafeNumberToFloat64, Ptr<UnsafeNumberToFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<UnsafeNumberToFloat64>) -> bool = Self::call_unsafe_number_to_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, UnsafeSmiTagFloat64, Ptr<UnsafeSmiTagFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<UnsafeSmiTagFloat64>) -> bool = Self::call_unsafe_smi_tag_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, UnsafeSmiTagHoleyFloat64, Ptr<UnsafeSmiTagHoleyFloat64>>: call(self, a: Ptr<NodeBase>, b: Ptr<UnsafeSmiTagHoleyFloat64>) -> bool = Self::call_unsafe_smi_tag_holey_float64);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, UnsafeSmiTagInt32, Ptr<UnsafeSmiTagInt32>>: call(self, a: Ptr<NodeBase>, b: Ptr<UnsafeSmiTagInt32>) -> bool = Self::call_unsafe_smi_tag_int32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, UnsafeSmiTagIntPtr, Ptr<UnsafeSmiTagIntPtr>>: call(self, a: Ptr<NodeBase>, b: Ptr<UnsafeSmiTagIntPtr>) -> bool = Self::call_unsafe_smi_tag_int_ptr);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, UnsafeSmiTagUint32, Ptr<UnsafeSmiTagUint32>>: call(self, a: Ptr<NodeBase>, b: Ptr<UnsafeSmiTagUint32>) -> bool = Self::call_unsafe_smi_tag_uint32);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, UnsafeSmiUntag, Ptr<UnsafeSmiUntag>>: call(self, a: Ptr<NodeBase>, b: Ptr<UnsafeSmiUntag>) -> bool = Self::call_unsafe_smi_untag);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, UnwrapStringWrapper, Ptr<UnwrapStringWrapper>>: call(self, a: Ptr<NodeBase>, b: Ptr<UnwrapStringWrapper>) -> bool = Self::call_unwrap_string_wrapper);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, UpdateJSArrayLength, Ptr<UpdateJSArrayLength>>: call(self, a: Ptr<NodeBase>, b: Ptr<UpdateJSArrayLength>) -> bool = Self::call_update_js_array_length);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, VirtualObject, Ptr<VirtualObject>>: call(self, a: Ptr<NodeBase>, b: Ptr<VirtualObject>) -> bool = Self::call_ptr::<VirtualObject>);
rt::forward!(HashEqEq<Ptr<ValueNode>> as CallWithValue<ValueNode, Phi, Ptr<Phi>>: call(self, a: Ptr<ValueNode>, b: Ptr<Phi>) -> bool = Self::call_ptr::<Phi>);
rt::forward!(HashEqEq<Ptr<NodeBase>> as CallWithValue<NodeBase, WeakMapPrototypeGet, Ptr<WeakMapPrototypeGet>>: call(self, a: Ptr<NodeBase>, b: Ptr<WeakMapPrototypeGet>) -> bool = Self::call_weak_map_prototype_get);
rt::forward!(HashEqEq<Ptr<ValueNode>> as CallWithValue<ValueNode, CheckedSmiSizedInt32, Ptr<CheckedSmiSizedInt32>>: call(self, a: Ptr<ValueNode>, b: Ptr<CheckedSmiSizedInt32>) -> bool = Self::call_checked_smi_sized_int32);
