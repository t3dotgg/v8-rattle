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

use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::functional::equal_to;
use crate::lib::memory::{
    ConstructAtChunkSourceChunk, ConstructWithU1, Destroy, allocator, allocator_traits, default_delete, unique_ptr,
};
use crate::lib::new::launder;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{Construct, PairRawHashSetIteratorBool_7, pair, piecewise_construct_t};
use crate::lib::vector::vector;
use crate::src::base::{hashing, iterator};
use crate::src::base::small_vector::SmallVector;
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::operator;
use crate::src::maglev::maglev_kna_map;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    ConstructAllocateOp, DecomposePair, DestroyWithAlloc, FlatHashMapPolicy, Transfer,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{DecomposeValue, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::Element;
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::hash_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    Apply, EmplaceDecomposable, EqualTo, FindOrPrepareInsert, FindOrPrepareInsertSmall, FindOrPrepareInsertSmallI32,
    RawHashSetIteratorZoneAllocator, ToSlot, Value, Value_2, raw_hash_set_2, raw_hash_set_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{
    HashWithSeed, HashWithSeedWithValue, HashWithSeed_2, MixingHashState,
};
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Node;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{Binding, Scope};
#[cfg(feature = "torque_base")]
use crate::lib::set::SetItem;
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::{Item, Symbol};
#[cfg(feature = "unittests")]
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::lib::functional::{EqualToI32, EqualToU16, EqualToU8};
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashI32, HashU16, HashU8};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::MoveOnlyAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::{DFAState, StateEqual, StateHash};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::Prefilter;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter_tree::{PrefilterEqual, PrefilterHash};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "v8")]
use crate::lib::optional::OptionalVariable;
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::Instruction;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MemoryAddress;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::AllocateOp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::Key;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::ElidedStringPart;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
#[cfg(feature = "v8")]
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    IS_LAYOUT_COMPATIBLE_VALUE, decompose_value_i32,
};
#[cfg(feature = "v8")]
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::InsertSlot;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{PooledPage, PooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::{HashMutablePage, MutablePage};
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::heap::slot_set::TypedSlots;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertInt32, AssertPeeled,
    AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType, BigIntBinaryOperation, BigIntCompare, BigIntNegate,
    BranchIfFloat64Compare, BranchIfFloat64IsHole, BranchIfFloat64IsUndefinedOrHole, BranchIfFloat64ToBooleanTrue,
    BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32BitwiseAndNonZero, BranchIfInt32Compare,
    BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue, BranchIfJSReceiver, BranchIfReferenceEqual,
    BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue, BranchIfTypedArrayBounds, BranchIfUint32Compare,
    BranchIfUndefinedOrNull, BranchIfUndetectable, BuiltinStringFromCharCode,
    BuiltinStringPrototypeCharCodeOrCodePointAt, CallBuiltin, CallForwardVarargs, CallKnownApiFunction,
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
    CheckedSmiUntag, CheckedUint32ToInt32, CheckpointedJump, ConsStringMap, ConstantGapMove, ConstructForwardVarargs,
    ConstructWithSpread, ConvertHoleToUndefined, ConvertReceiver, CreateArrayLiteral, CreateClosure,
    CreateFastArrayElements, CreateFunctionContext, CreateObjectLiteral, CreateRegExpLiteral,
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
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
#[cfg(feature = "v8")]
use crate::src::objects::js_objects::JSObject;
#[cfg(feature = "v8")]
use crate::src::objects::managed::CppGCManagedBase;
#[cfg(feature = "v8")]
use crate::src::objects::objects::{KeyEqualSafe, ObjectHasher};
#[cfg(feature = "v8")]
use crate::src::objects::string::{ExternalString, String};
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
#[cfg(feature = "v8")]
use crate::src::objects::union::UnionCppGCManagedBase;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVector;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::AllocatorStringPairFn;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::tuple_2;

/// We only allow a maximum of 1 SOO element, which makes the implementation
/// much simpler. Complications with multiple SOO elements include:
/// - Satisfying the guarantee that erasing one element doesn't invalidate
///   iterators to other elements means we would probably need actual SOO
///   control bytes.
/// - In order to prevent user code from depending on iteration order for small
///   tables, we would need to randomize the iteration order somehow.
#[inline]
pub unsafe fn hashtable_soo_capacity() -> usize { 1 }

/// HashtableTypeInfo bundles the numeric properties of a raw_hash_set<T, ...>
/// instantiation. It is defined here (rather than in raw_hash_set.h) so that
/// hashtablez sampling can receive a pointer to it instead of several separate
/// size arguments.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashtableTypeInfo {
    /// 8 bytes
    pub slot_size: u32,
    /// `alignof(slot_type) - 1`. Storing the mask instead of the alignment lets
    /// `align_up_to_mask` compute `(offset + mask) & ~mask` without negation.
    pub slot_align_mask: u16,
    pub soo_enabled: bool,
    pub bits: u8,
    /// 8 bytes
    pub key_size: u32,
    pub value_size: u32,
}

impl HashtableTypeInfo {
    #[inline(always)]
    pub unsafe fn is_hashtablez_enabled(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_hashtablez_enabled(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 0, 1, value as u8)
    }

    /// True if `alignof(slot_type) > alignof(size_t)` or the allocator is not
    /// `std::allocator`. When true, the policy object is an instance of
    /// `CustomAllocPolicy`.
    #[inline(always)]
    pub unsafe fn is_custom_alloc(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_custom_alloc(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 1, 1, value as u8)
    }
}

impl HashtableTypeInfo {
    #[inline]
    pub unsafe fn soo_capacity(self) -> u8 { (if self.soo_enabled { hashtable_soo_capacity() } else { 0usize }) as u8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedType<const ALIGNMENT: usize, T = Ptr<rt::c_void>> {
    /// When alignment is sufficient for the allocated memory to store pointers,
    /// include a pointer member so that swisstable backing arrays end up in the
    /// pointer-containing partition for heap partitioning.
    pub pointer: T,
}

pub trait New<T, _Up>: Sized {
    unsafe fn new(p1: T) -> Self;
}

/// Allocates at least n bytes aligned to the specified alignment.
/// Alignment must be a power of 2. It must be positive.
///
/// Note that many allocators don't honor alignment requirements above certain
/// threshold (usually either alignof(std::max_align_t) or alignof(void*)).
/// Allocate() doesn't apply alignment corrections. If the underlying allocator
/// returns insufficiently alignment pointer, that's what you are going to get.
pub unsafe fn allocate<Alloc: Copy, T: Copy, U: Copy, V: Copy>(alloc_: Ptr<Alloc>, n: usize) -> Ptr<rt::c_void>
where
    T: New<Alloc, U>,
    allocator_traits<T>: Allocate<T, V>,
{
    // On macOS, "mem_alloc" is a #define with one argument defined in
    // rpc/types.h, so we can't name the variable "mem_alloc" and initialize it
    // with the "foo(bar)" syntax.
    let mut my_mem_alloc = <T as New<Alloc, U>>::new(*alloc_);
    let p = <allocator_traits<T> as Allocate<T, V>>::allocate(
        my_mem_alloc.p(),
        n.wrapping_add(size_of::<V>()).wrapping_sub(1) / size_of::<V>(),
    )
    .cast::<rt::c_void>();
    p
}

pub trait Allocate<_Alloc, T>: Sized {
    unsafe fn allocate(__a: Ptr<_Alloc>, __n: usize) -> Ptr<T>;
}

/// Returns true if the destruction of the value with given Allocator will be
/// trivial.
#[inline]
pub unsafe fn is_destruction_trivial() -> false_type { rt::zeroed!(false_type) }

/// The pointer must have been previously obtained by calling
/// Allocate<Alignment>(alloc, n).
pub unsafe fn deallocate<T: Copy, U: Copy>(alloc_: Ptr<allocator<T>>, p: Ptr<rt::c_void>, n: usize) {
    // On macOS, "mem_alloc" is a #define with one argument defined in
    // rpc/types.h, so we can't name the variable "mem_alloc" and initialize it
    // with the "foo(bar)" syntax.
    let mut my_mem_alloc = allocator::<U>::new(*alloc_);
    allocator_traits::<allocator<U>>::deallocate(
        my_mem_alloc.p(),
        p.cast(),
        n.wrapping_add(size_of::<U>()).wrapping_sub(1) / size_of::<U>(),
    );
}

/// Ensures the argument is a std::pair, and returns std::pair::first as const&.
/// Necessary for proper handling of public subclasses of std::pair.
pub unsafe fn pair_const_first<T1: Copy, T2: Copy>(p: Ptr<pair<T1, T2>>) -> Ptr<T1> { p.first.p() }

/// A helper function for implementing apply() in map policies.
pub unsafe fn decompose_pair<T: Copy, U: Copy, V: Copy, W: Copy>(f: Ptr<EqualElement<T, U>>, p: Ptr<pair<V, W>>) -> bool
where
    EqualElement<T, U>: CallWithLhsConst<V, W, Ptr<V>, Ptr<W>>,
{
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    <EqualElement<T, U> as CallWithLhsConst<V, W, Ptr<V>, Ptr<W>>>::call(
        &f,
        *pair_const_first(p),
        p.first.p(),
        p.second.p(),
    )
}

#[cfg(feature = "v8")]
pub unsafe fn decompose_pair_equal_element_string<T: Copy, U: Copy>(
    f: EqualElement<T, StringEq>,
    p: Ptr<pair<string, U>>,
) -> bool
where
    EqualElement<T, StringEq>: CallWithLhsString<U, Ptr<U>>,
{
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    <EqualElement<T, StringEq> as CallWithLhsString<U, Ptr<U>>>::call(
        &f,
        pair_const_first(p),
        p.first.p(),
        p.second.p(),
    )
}

#[cfg(feature = "v8")]
pub unsafe fn decompose_pair_ptrrtcvoid<T: Copy>(
    f: Ptr<EqualElement<Ptr<rt::c_void>, HashEqEq<Ptr<Isolate>>>>,
    p: Ptr<pair<Ptr<Isolate>, vector<T, allocator<T>>>>,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    f.call_isolate(*pair_const_first(p), p.first.p(), p.second.p())
}

pub unsafe fn decompose_pair_equal_element_pair_ref<T: Copy, U: Copy, V: Copy>(
    f: EqualElement<T, U>,
    p: Ptr<pair<T, V>>,
) -> bool
where
    EqualElement<T, U>: CallWithLhsStringView<T, V, Ptr<T>, Ptr<V>>,
{
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    <EqualElement<T, U> as CallWithLhsStringView<T, V, Ptr<T>, Ptr<V>>>::call(
        &f,
        *pair_const_first(p),
        p.first.p(),
        p.second.p(),
    )
}

pub unsafe fn decompose_pair_hash_element_2<T: Copy, const N: bool, const M: usize, U: Copy, V: Copy>(
    f: Ptr<HashElement<T, N, M>>,
    p: Ptr<pair<U, V>>,
) -> usize
where
    HashElement<T, N, M>: CallWithHeapObjectHeaderConst<U, U, V, Ptr<U>, Ptr<V>>,
{
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    <HashElement<T, N, M> as CallWithHeapObjectHeaderConst<U, U, V, Ptr<U>, Ptr<V>>>::call(
        &f,
        *pair_const_first(p),
        p.first.p(),
        p.second.p(),
    )
}

pub unsafe fn decompose_pair_hash_element<T: Copy, const N: bool, const M: usize, U: Copy, V: Copy>(
    f: Ptr<HashElement<T, N, M>>,
    p: Ptr<pair<U, V>>,
) -> usize
where
    HashElement<T, N, M>: CallWithHeapObjectHeaderConst<Ptr<U>, U, V, Ptr<U>, Ptr<V>>,
{
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    <HashElement<T, N, M> as CallWithHeapObjectHeaderConst<Ptr<U>, U, V, Ptr<U>, Ptr<V>>>::call(
        &f,
        pair_const_first(p),
        p.first.p(),
        p.second.p(),
    )
}

pub unsafe fn decompose_pair_hash_element_3<T: Copy, U: Copy, V: Copy>(
    f: HashElement<T, false, 8>,
    p: Ptr<pair<U, V>>,
) -> usize
where
    HashElement<T, false, 8>: CallMutablePage<U, V, Ptr<U>, Ptr<V>>,
{
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    <HashElement<T, false, 8> as CallMutablePage<U, V, Ptr<U>, Ptr<V>>>::call(
        &f,
        *pair_const_first(p),
        p.first.p(),
        p.second.p(),
    )
}

pub unsafe fn decompose_pair_emplace_decomposable<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    f: Ptr<EmplaceDecomposable<T>>,
    p: Ptr<pair<U, V>>,
) -> pair<W, bool>
where
    EmplaceDecomposable<T>: CallAstRawString<U, V, W, U, V, X>,
{
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    <EmplaceDecomposable<T> as CallAstRawString<U, V, W, U, V, X>>::call(
        &f,
        pair_const_first(p),
        p.first.p(),
        p.second.p(),
    )
}

#[cfg(feature = "v8")]
pub unsafe fn decompose_pair_emplace_decomposable_2<T: Copy, U: Copy>(
    f: Ptr<
        EmplaceDecomposable<
            raw_hash_set<FlatHashMapPolicy<T, U>, hash::Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>,
        >,
    >,
    p: Ptr<pair<T, U>>,
) -> pair<
    RawHashSetIteratorZoneAllocator<
        FlatHashMapPolicy<T, U>,
        hash::Hash<T>,
        equal_to<T>,
        ZoneAllocator<pair<T, U>>,
        map_slot_type<T, U>,
    >,
    bool,
>
where
    raw_hash_set<FlatHashMapPolicy<T, U>, hash::Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>:
        FindOrPrepareInsertSmall<T, map_slot_type<T, U>> + ToSlot<map_slot_type<T, U>>,
    HashElement<hash::Hash<T>, true, 0>: Call<T, T>,
    FlatHashMapPolicy<T, U>: Value_2<hash::Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>,
    pair<T, U>: ConstructWithU1<T, U, T, U> + ConstructWithU1<T, U, T, U>,
    hash_policy_traits<FlatHashMapPolicy<T, U>>:
        Apply<Ptr<EqualElement<T, equal_to<T>>>, pair<T, U>, bool, EqualElement<T, equal_to<T>>, Ptr<pair<T, U>>, ()>,
    FunctionRef<unsafe fn(usize, usize) -> usize>:
        function_ref::New<HashKey<hash::Hash<T>, T, true, 0>, HashKey<hash::Hash<T>, T, true, 0>>,
{
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    f.call::<T>(pair_const_first(p), p.first.p(), p.second.p())
}

pub trait CallWithHeapObjectHeaderConst<T, K, U, Args0, Args1>: Sized {
    unsafe fn call(&self, key: T, p2: Args0, p3: Args1) -> usize;
}

pub trait CallMutablePage<K, T, Args0, Args1>: Sized {
    unsafe fn call(&self, key: K, p2: Args0, p3: Args1) -> usize;
}

pub trait CallWithLhsConst<K2, T, Args0, Args1>: Sized {
    unsafe fn call(&self, lhs: K2, p2: Args0, p3: Args1) -> bool;
}

pub trait CallWithLhsString<T, Args1>: Sized {
    unsafe fn call(&self, lhs: Ptr<string>, p2: Ptr<string>, p3: Args1) -> bool;
}

pub trait CallWithLhsStringView<K1, T, Args0, Args1>: Sized {
    unsafe fn call(&self, lhs: K1, p2: Args0, p3: Args1) -> bool;
}

pub trait CallAstRawString<T, U, V, Args0, Args1, W>: Sized {
    unsafe fn call(&self, key: Ptr<T>, args: Ptr<T>, args_2: Ptr<U>) -> pair<V, bool>;
}

impl<V: Copy, W: Copy, T: Copy, U: Copy> DecomposePair<V, W, bool, EqualElement<T, U>, Ptr<pair<V, W>>, ()>
    for Ptr<EqualElement<T, U>>
where
    EqualElement<T, U>: CallWithLhsConst<V, W, Ptr<V>, Ptr<W>>,
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, p: Ptr<pair<V, W>>) -> bool { decompose_pair::<T, U, V, W>(f, p) }
}

#[cfg(feature = "v8")]
impl<U: Copy, T: Copy> DecomposePair<string, U, bool, EqualElement<T, StringEq>, Ptr<pair<string, U>>, ()>
    for EqualElement<T, StringEq>
where
    Self: CallWithLhsString<U, Ptr<U>>,
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, p: Ptr<pair<string, U>>) -> bool {
        decompose_pair_equal_element_string::<T, U>(f, p)
    }
}

impl<U: Copy, V: Copy, T: Copy, const N: bool, const M: usize>
    DecomposePair<U, V, usize, HashElement<T, N, M>, Ptr<pair<U, V>>, ()> for Ptr<HashElement<T, N, M>>
where
    HashElement<T, N, M>: CallWithHeapObjectHeaderConst<U, U, V, Ptr<U>, Ptr<V>>,
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, p: Ptr<pair<U, V>>) -> usize {
        decompose_pair_hash_element_2::<T, N, M, U, V>(f, p)
    }
}

impl<U: Copy, V: Copy, T: Copy> DecomposePair<U, V, usize, HashElement<T, false, 8>, Ptr<pair<U, V>>, ()>
    for HashElement<T, false, 8>
where
    Self: CallMutablePage<U, V, Ptr<U>, Ptr<V>>,
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, p: Ptr<pair<U, V>>) -> usize { decompose_pair_hash_element_3::<T, U, V>(f, p) }
}

impl<U: Copy, V: Copy, W: Copy, T: Copy, X: Copy>
    DecomposePair<U, V, pair<W, bool>, EmplaceDecomposable<T>, pair<U, V>, X> for Ptr<EmplaceDecomposable<T>>
where
    EmplaceDecomposable<T>: CallAstRawString<U, V, W, U, V, X>,
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, p: Ptr<pair<U, V>>) -> pair<W, bool> {
        decompose_pair_emplace_decomposable::<T, U, V, W, X>(f, p)
    }
}

pub unsafe fn decompose_pair_emplace_decomposable_3<K: Copy, V_2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    f: Ptr<EmplaceDecomposable<T>>,
    k: Ptr<U>,
    v: Ptr<V>,
) -> pair<W, bool>
where
    EmplaceDecomposable<T>: CallAstRawString<U, V, W, K, V_2, X>,
{
    let key = k;
    <EmplaceDecomposable<T> as CallAstRawString<U, V, W, K, V_2, X>>::call(&f, key, k, v)
}

#[cfg(feature = "v8")]
pub unsafe fn decompose_pair_emplace_decomposable_4<V: Copy, T: Copy, U: Copy>(
    f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashMapPolicy<Ptr<T>, U>>>>,
    k: Ptr<Ptr<T>>,
    v: Ptr<U>,
) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<Ptr<T>, U>, map_slot_type<Ptr<T>, U>>, bool>
where
    raw_hash_set_2<FlatHashMapPolicy<Ptr<T>, U>>: FindOrPrepareInsertSmallI32<Ptr<T>, map_slot_type<Ptr<T>, U>>
        + EqualTo<Ptr<T>, map_slot_type<Ptr<T>, U>, Ptr<T>>,
    HashEqHash<Ptr<T>>: HashWithSeed_2<T, Ptr<T>>,
    FlatHashMapPolicy<Ptr<T>, U>: Value,
    FunctionRef<unsafe fn(usize, usize) -> usize>:
        function_ref::New<HashKey<HashEqHash<Ptr<T>>, Ptr<T>, true, 0>, HashKey<HashEqHash<Ptr<T>>, Ptr<T>, true, 0>>,
    pair<Ptr<T>, U>: iterator::New<Ptr<T>, Ptr<U>, Ptr<Ptr<T>>, V> + iterator::New<Ptr<T>, Ptr<U>, Ptr<Ptr<T>>, V>,
{
    let key = k;
    f.call_2::<V>(key, k, v)
}

/// A helper function for implementing apply() in set policies.
pub unsafe fn decompose_value_equal_element_3<T: Copy, U: Copy, V: Copy>(f: EqualElement<T, U>, arg: Ptr<V>) -> bool
where
    EqualElement<T, U>: CallWithLhsJsObject<V, Ptr<V>>,
{
    let key = arg;
    <EqualElement<T, U> as CallWithLhsJsObject<V, Ptr<V>>>::call(&f, *key, arg)
}

pub unsafe fn decompose_value_equal_element_2<T: Copy, U: Copy, V: Copy, W: Copy>(
    f: Ptr<EqualElement<T, U, V>>,
    arg: Ptr<W>,
) -> bool
where
    EqualElement<T, U, V>: CallWithLhs<W, W, Ptr<W>>,
{
    let key = arg;
    <EqualElement<T, U, V> as CallWithLhs<W, W, Ptr<W>>>::call(&f, *key, arg)
}

pub unsafe fn decompose_value_equal_element<T: Copy, U: Copy>(f: Ptr<EqualElement<T, U, Ptr<T>>>, arg: Ptr<T>) -> bool
where
    EqualElement<T, U, Ptr<T>>: CallWithLhs<Ptr<T>, T, Ptr<T>>,
{
    let key = arg;
    <EqualElement<T, U, Ptr<T>> as CallWithLhs<Ptr<T>, T, Ptr<T>>>::call(&f, key, arg)
}

pub unsafe fn decompose_value_hash_element_2<T: Copy, const N: bool, const M: usize, U: Copy>(
    f: Ptr<HashElement<T, N, M>>,
    arg: Ptr<U>,
) -> usize
where
    HashElement<T, N, M>: CallWithHeapObjectHeader<U, U, Ptr<U>>,
{
    let key = arg;
    <HashElement<T, N, M> as CallWithHeapObjectHeader<U, U, Ptr<U>>>::call(&f, *key, arg)
}

pub unsafe fn decompose_value_hash_element<T: Copy, const N: bool, const M: usize, U: Copy>(
    f: Ptr<HashElement<T, N, M>>,
    arg: Ptr<U>,
) -> usize
where
    HashElement<T, N, M>: CallWithHeapObjectHeader<Ptr<U>, U, Ptr<U>>,
{
    let key = arg;
    <HashElement<T, N, M> as CallWithHeapObjectHeader<Ptr<U>, U, Ptr<U>>>::call(&f, key, arg)
}

#[cfg(feature = "v8")]
pub unsafe fn decompose_value_object_hasher<T: Copy>(f: HashElement<ObjectHasher, false, 8>, arg: Ptr<T>) -> usize
where
    HashElement<ObjectHasher, false, 8>: CallString<T, Ptr<T>>,
{
    let key = arg;
    <HashElement<ObjectHasher, false, 8> as CallString<T, Ptr<T>>>::call(&f, *key, arg)
}

pub unsafe fn decompose_value<Arg: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    f: Ptr<EmplaceDecomposable<T>>,
    arg: Ptr<U>,
) -> pair<V, bool>
where
    EmplaceDecomposable<T>: CallWithArgs<U, V, Arg, W>,
{
    let key = arg;
    <EmplaceDecomposable<T> as CallWithArgs<U, V, Arg, W>>::call(&f, key, arg)
}

pub unsafe fn decompose_value_emplace_decomposable<T: Copy, U: Copy>(
    f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<T>>>>,
    arg: Ptr<T>,
) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<T>, T>, bool>
where
    raw_hash_set_2<FlatHashSetPolicy<T>>: FindOrPrepareInsert<T, T, U>,
    Ptr<T>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<T>, 0, 0, false>,
{
    let key = arg;
    f.call_2::<U>(key, arg)
}

pub trait CallWithHeapObjectHeader<T, K, Args0>: Sized {
    unsafe fn call(&self, key: T, p2: Args0) -> usize;
}

pub trait CallString<K, Args0>: Sized {
    unsafe fn call(&self, key: K, p2: Args0) -> usize;
}

pub trait CallWithLhsJsObject<K2, Args0>: Sized {
    unsafe fn call(&self, lhs: K2, p2: Args0) -> bool;
}

pub trait CallWithLhs<T, K2, Args0>: Sized {
    unsafe fn call(&self, lhs: T, p2: Args0) -> bool;
}

pub trait CallWithArgs<T, U, Args0, V>: Sized {
    unsafe fn call(&self, key: Ptr<T>, args: Ptr<T>) -> pair<U, bool>;
}

impl<V: Copy, T: Copy, U: Copy> DecomposeValue<V, bool, EqualElement<T, U>, Ptr<V>, ()> for EqualElement<T, U>
where
    Self: CallWithLhsJsObject<V, Ptr<V>>,
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: Ptr<V>) -> bool { decompose_value_equal_element_3::<T, U, V>(f, arg) }
}

impl<W: Copy, T: Copy, U: Copy, V: Copy> DecomposeValue<W, bool, EqualElement<T, U, V>, Ptr<W>, ()>
    for Ptr<EqualElement<T, U, V>>
where
    EqualElement<T, U, V>: CallWithLhs<W, W, Ptr<W>>,
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: Ptr<W>) -> bool { decompose_value_equal_element_2::<T, U, V, W>(f, arg) }
}

impl<U: Copy, T: Copy, const N: bool, const M: usize> DecomposeValue<U, usize, HashElement<T, N, M>, Ptr<U>, ()>
    for Ptr<HashElement<T, N, M>>
where
    HashElement<T, N, M>: CallWithHeapObjectHeader<U, U, Ptr<U>>,
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: Ptr<U>) -> usize { decompose_value_hash_element_2::<T, N, M, U>(f, arg) }
}

#[cfg(feature = "v8")]
impl<T: Copy> DecomposeValue<T, usize, HashElement<ObjectHasher, false, 8>, Ptr<T>, ()>
    for HashElement<ObjectHasher, false, 8>
where
    Self: CallString<T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: Ptr<T>) -> usize { decompose_value_object_hasher::<T>(f, arg) }
}

impl<U: Copy, V: Copy, T: Copy, Arg: Copy, W: Copy> DecomposeValue<U, pair<V, bool>, EmplaceDecomposable<T>, Arg, W>
    for Ptr<EmplaceDecomposable<T>>
where
    EmplaceDecomposable<T>: CallWithArgs<U, V, Arg, W>,
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: Ptr<U>) -> pair<V, bool> { decompose_value::<Arg, T, U, V, W>(f, arg) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<InsertSlot> as DecomposeValue<i32, PairRawHashSetIteratorBool_7, InsertSlot, Ptr<i32>, ()>: decompose_value(f: Self, arg: Ptr<i32>) -> PairRawHashSetIteratorBool_7 = decompose_value_i32);

/// Helper functions for asan and msan.
#[inline]
pub unsafe fn sanitizer_poison_memory_region(m: Ptr<rt::c_void>, s: usize) {}

#[inline]
pub unsafe fn sanitizer_poison_object<T: Copy>(object: Ptr<T>) {}

#[inline]
pub unsafe fn sanitizer_unpoison_object<T: Copy>(object: Ptr<T>) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLayoutCompatible<K, V> {
    pub _empty: u8,
    pub _of: PhantomData<(K, V)>,
}

#[cfg(feature = "unittests")]
pub type IsLayoutCompatibleASTNode = IsLayoutCompatible<i32, vector<Ptr<ASTNode>, allocator<Ptr<ASTNode>>>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleBasicBlock =
    IsLayoutCompatible<pair<Ptr<ValueNode>, Ptr<ValueNode>>, ZoneVector<Ptr<BasicBlock>>>;

#[cfg(feature = "unittests")]
pub type IsLayoutCompatibleMoveOnlyAny =
    IsLayoutCompatible<string, unique_ptr<MoveOnlyAny, default_delete<MoveOnlyAny>>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatiblePooledVirtualMemory =
    IsLayoutCompatible<Ptr<Isolate>, vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatiblePooledPage = IsLayoutCompatible<Ptr<Isolate>, vector<PooledPage, allocator<PooledPage>>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleTypedSlots =
    IsLayoutCompatible<Ptr<MutablePage>, unique_ptr<TypedSlots, default_delete<TypedSlots>>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleElidedStringPart = IsLayoutCompatible<V<String>, pair<ElidedStringPart, ElidedStringPart>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatiblePhi = IsLayoutCompatible<Ptr<BasicBlock>, Ptr<ZoneVector<pair<Ptr<Phi>, Key>>>>;

/// The internal storage type for key-value containers like flat_hash_map.
///
/// It is convenient for the value_type of a flat_hash_map<K, V> to be
/// pair<const K, V>; the "const K" prevents accidental modification of the key
/// when dealing with the reference returned from find() and similar methods.
/// However, this creates other problems; we want to be able to emplace(K, V)
/// efficiently with move operations, and similarly be able to move a
/// pair<K, V> in insert().
///
/// The solution is this union, which aliases the const and non-const versions
/// of the pair. This also allows flat_hash_map<const K, V> to work, even though
/// that has the same efficiency issues with move in emplace() and insert() -
/// but people do it anyway.
///
/// If kMutableKeys is false, only the value member can be accessed.
///
/// If kMutableKeys is true, key can be accessed through all slots while value
/// and mutable_value must be accessed only via INITIALIZED slots. Slots are
/// created and destroyed via mutable_value so that the key can be moved later.
///
/// Accessing one of the union fields while the other is active is safe as
/// long as they are layout-compatible, which is guaranteed by the definition of
/// kMutableKeys. For C++11, the relevant section of the standard is
/// https://timsong-cpp.github.io/cppwp/n3337/class.mem#19 (9.2.19)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_type<K, V> {
    pub value: pair<K, V>,
}

impl<K: Copy, V: Copy> map_slot_type<K, V> {
    #[inline(always)]
    pub unsafe fn mutable_value(&self) -> Ptr<pair<K, V>> { Ptr::new(&raw const self.value as *mut pair<K, V>) }

    #[inline(always)]
    pub unsafe fn key(&self) -> Ptr<K> { Ptr::new(&raw const self.value as *mut K) }
}

#[cfg(feature = "unittests")]
pub type MapSlotTypeASTNode = map_slot_type<i32, vector<Ptr<ASTNode>, allocator<Ptr<ASTNode>>>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeBasicBlock = map_slot_type<pair<Ptr<ValueNode>, Ptr<ValueNode>>, ZoneVector<Ptr<BasicBlock>>>;

#[cfg(feature = "unittests")]
pub type MapSlotTypeMoveOnlyAny = map_slot_type<string, unique_ptr<MoveOnlyAny, default_delete<MoveOnlyAny>>>;

#[cfg(feature = "v8")]
pub type MapSlotTypePooledVirtualMemory =
    map_slot_type<Ptr<Isolate>, vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>>;

#[cfg(feature = "v8")]
pub type MapSlotTypePooledPage = map_slot_type<Ptr<Isolate>, vector<PooledPage, allocator<PooledPage>>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeTypedSlots = map_slot_type<Ptr<MutablePage>, unique_ptr<TypedSlots, default_delete<TypedSlots>>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeElidedStringPart = map_slot_type<V<String>, pair<ElidedStringPart, ElidedStringPart>>;

#[cfg(feature = "v8")]
pub type MapSlotTypePhi = map_slot_type<Ptr<BasicBlock>, Ptr<ZoneVector<pair<Ptr<Phi>, Key>>>>;

impl<K: Copy, V: Copy> map_slot_type<K, V> {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: rt::room::<pair<K, V>>() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_policy<K, V> {
    pub _empty: u8,
    pub _of: PhantomData<(K, V)>,
}

#[cfg(feature = "unittests")]
pub type MapSlotPolicyASTNode = map_slot_policy<i32, vector<Ptr<ASTNode>, allocator<Ptr<ASTNode>>>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyBasicBlock = map_slot_policy<pair<Ptr<ValueNode>, Ptr<ValueNode>>, ZoneVector<Ptr<BasicBlock>>>;

#[cfg(feature = "unittests")]
pub type MapSlotPolicyMoveOnlyAny = map_slot_policy<string, unique_ptr<MoveOnlyAny, default_delete<MoveOnlyAny>>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyPooledVirtualMemory =
    map_slot_policy<Ptr<Isolate>, vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyPooledPage = map_slot_policy<Ptr<Isolate>, vector<PooledPage, allocator<PooledPage>>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyTypedSlots =
    map_slot_policy<Ptr<MutablePage>, unique_ptr<TypedSlots, default_delete<TypedSlots>>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyElidedStringPart = map_slot_policy<V<String>, pair<ElidedStringPart, ElidedStringPart>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyPhi = map_slot_policy<Ptr<BasicBlock>, Ptr<ZoneVector<pair<Ptr<Phi>, Key>>>>;

impl<K: Copy, V: Copy> map_slot_policy<K, V> {
    #[inline]
    pub unsafe fn emplace(slot: Ptr<map_slot_type<K, V>>) {
        // The construction of union doesn't do anything at runtime but it allows us
        // to access its members without violating aliasing rules.
        rt::new_at(slot, map_slot_type::<K, V>::new());
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_allocator<Args0: Copy, Args1: Copy, T: Copy>(
        alloc_: Ptr<allocator<pair<K, V>>>,
        slot: Ptr<map_slot_type<K, V>>,
        args: Ptr<K>,
        args_2: Ptr<T>,
    ) where
        pair<K, V>: iterator::New<K, T, Args0, Args1> + iterator::New<K, T, Args0, Args1>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::construct_with_2_args::<pair<K, V>, Args0, Args1, _, _, T>(
                *alloc_,
                slot.mutable_value(),
                *args,
                *args_2,
            );
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_with_2_args::<_, Args0, Args1, _, _, T>(
                *alloc_,
                slot.value.p(),
                *args,
                *args_2,
            );
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_allocator_2<Args0: Copy, Args1: Copy, T: Copy, U: Copy>(
        alloc_: Ptr<allocator<pair<K, V>>>,
        slot: Ptr<map_slot_type<K, V>>,
        args: Ptr<T>,
        args_2: Ptr<U>,
    ) where
        pair<K, V>: iterator::New<T, Ptr<U>, Args0, Args1> + iterator::New<T, Ptr<U>, Args0, Args1>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::construct_with_2_args::<pair<K, V>, Args0, Args1, _, _, _>(
                *alloc_,
                slot.mutable_value(),
                *args,
                args_2,
            );
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_with_2_args::<_, Args0, Args1, _, _, _>(
                *alloc_,
                slot.value.p(),
                *args,
                args_2,
            );
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_zone_allocator<Args0: Copy, Args1: Copy, T: Copy, U: Copy>(
        alloc_: Ptr<ZoneAllocator<pair<K, V>>>,
        slot: Ptr<map_slot_type<K, V>>,
        args: Ptr<T>,
        args_2: Ptr<U>,
    ) where
        pair<K, V>: iterator::New<T, U, Args0, Args1> + iterator::New<T, U, Args0, Args1>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_with_2_args::<pair<K, V>, Args0, Args1, _, _, _>(
                alloc_,
                slot.mutable_value(),
                *args,
                *args_2,
            );
        } else {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_with_2_args::<_, Args0, Args1, _, _, _>(
                alloc_,
                slot.value.p(),
                *args,
                *args_2,
            );
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_tuple_zone_allocator<T: Copy>(
        alloc_: Ptr<ZoneAllocator<pair<K, V>>>,
        slot: Ptr<map_slot_type<K, V>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<T>>>,
        args_3: Ptr<tuple_0>,
    ) where
        pair<K, V>: maglev_kna_map::New<T, Ptr<T>> + maglev_kna_map::New<T, Ptr<T>>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_ref_tuple::<Ptr<ZoneAllocator<pair<K, V>>>, K, V, T>(
                alloc_,
                slot.mutable_value(),
                *args,
                *args_2,
                *args_3,
            );
        } else {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_ref_tuple::<Ptr<ZoneAllocator<pair<K, V>>>, K, V, T>(
                alloc_,
                slot.value.p(),
                *args,
                *args_2,
                *args_3,
            );
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_tuple_allocator<T: Copy>(
        alloc_: Ptr<allocator<pair<K, V>>>,
        slot: Ptr<map_slot_type<K, V>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<T>>>,
        args_3: Ptr<tuple_0>,
    ) where
        pair<K, V>: maglev_kna_map::New<T, Ptr<T>> + maglev_kna_map::New<T, Ptr<T>>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::construct_ref_tuple::<allocator<pair<K, V>>, K, V, T>(
                *alloc_,
                slot.mutable_value(),
                *args,
                *args_2,
                *args_3,
            );
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_ref_tuple::<allocator<pair<K, V>>, K, V, T>(
                *alloc_,
                slot.value.p(),
                *args,
                *args_2,
                *args_3,
            );
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_zone_allocator_move<Args0: Copy>(
        alloc_: Ptr<ZoneAllocator<pair<K, V>>>,
        slot: Ptr<map_slot_type<K, V>>,
        args: Ptr<K>,
        args_2: Ptr<V>,
    ) where
        pair<K, V>: ConstructWithU1<K, V, Args0, V> + ConstructWithU1<K, V, Args0, V>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_with_2_args_ref_2::<pair<K, V>, _, _, _, Args0, V>(
                alloc_,
                slot.mutable_value(),
                *args,
                args_2,
            );
        } else {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_with_2_args_ref_2::<_, _, _, _, Args0, V>(
                alloc_,
                slot.value.p(),
                *args,
                args_2,
            );
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr(
        alloc_: Ptr<allocator<pair<K, V>>>,
        slot: Ptr<map_slot_type<K, V>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<K>>>,
        args_3: Ptr<tuple_0>,
    ) where
        pair<K, V>: Construct<K, Ptr<K>> + Construct<K, Ptr<K>>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::construct_with_3_args_allocator_ref::<pair<K, V>, _, _, _>(
                *alloc_,
                slot.mutable_value(),
                *args,
                *args_2,
                *args_3,
            );
        } else {
            allocator_traits::construct_with_3_args_allocator_ref(*alloc_, slot.value.p(), *args, *args_2, *args_3);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy<T: Copy>(alloc_: Ptr<allocator<T>>, slot: Ptr<map_slot_type<K, V>>) -> false_type
    where
        pair<K, V>: Destroy + Destroy,
    {
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<T>>::destroy::<pair<K, V>, allocator<T>, ()>(*alloc_, slot.mutable_value());
        } else {
            allocator_traits::<allocator<T>>::destroy::<pair<K, V>, allocator<T>, ()>(*alloc_, slot.value.p());
        }
        is_destruction_trivial()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_allocator(
        alloc_: Ptr<allocator<pair<K, V>>>,
        new_slot: Ptr<map_slot_type<K, V>>,
        old_slot: Ptr<map_slot_type<K, V>>,
    ) -> false_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: false_type = rt::zeroed!(false_type);
        Self::emplace(new_slot);
        if is_relocatable.to_value_type::<true>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder(new_slot.value.p()).cast::<rt::c_void>(),
                old_slot.value.p().cast::<rt::c_void>(),
                size_of::<pair<K, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::construct_with_arg::<pair<K, V>, pair<K, V>, _, _, 0, 0, false>(
                *alloc_,
                new_slot.mutable_value(),
                *old_slot.mutable_value(),
            );
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_with_arg::<_, pair<K, V>, _, _, 0, 0, false>(
                *alloc_,
                new_slot.value.p(),
                old_slot.value,
            );
        }
        is_relocatable
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_allocator_2<const N: bool>(
        alloc_: Ptr<allocator<pair<K, V>>>,
        new_slot: Ptr<map_slot_type<K, V>>,
        old_slot: Ptr<map_slot_type<K, V>>,
    ) -> false_type
    where
        Ptr<pair<K, V>>: ConstructAtChunkSourceChunk<Ptr<pair<K, V>>, pair<K, V>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<pair<K, V>>, pair<K, V>, 0, 0, false>,
    {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: false_type = rt::zeroed!(false_type);
        Self::emplace(new_slot);
        if is_relocatable.to_value_type::<N>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder(new_slot.value.p()).cast::<rt::c_void>(),
                old_slot.value.p().cast::<rt::c_void>(),
                size_of::<pair<K, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::construct_with_arg::<
                pair<K, V>,
                pair<K, V>,
                _,
                Ptr<pair<K, V>>,
                0,
                0,
                false,
            >(*alloc_, new_slot.mutable_value(), old_slot.mutable_value());
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_with_arg::<_, pair<K, V>, _, _, 0, 0, false>(
                *alloc_,
                new_slot.value.p(),
                old_slot.value.p(),
            );
        }
        is_relocatable
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_ptr<T: Copy, const N: bool>(
        alloc_: Ptr<ZoneAllocator<T>>,
        new_slot: Ptr<map_slot_type<K, V>>,
        old_slot: Ptr<map_slot_type<K, V>>,
    ) -> false_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: false_type = rt::zeroed!(false_type);
        Self::emplace(new_slot);
        if is_relocatable.to_value_type::<N>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder(new_slot.value.p()).cast::<rt::c_void>(),
                old_slot.value.p().cast::<rt::c_void>(),
                size_of::<pair<K, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<T>>::construct_with_arg::<pair<K, V>, pair<K, V>, _, _, 0, 0, false>(
                alloc_,
                new_slot.mutable_value(),
                *old_slot.mutable_value(),
            );
        } else {
            allocator_traits::<ZoneAllocator<T>>::construct_with_arg::<_, pair<K, V>, _, _, 0, 0, false>(
                alloc_,
                new_slot.value.p(),
                old_slot.value,
            );
        }
        is_relocatable
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer<T: Copy, const N: usize, const M: usize>(
        alloc_: Ptr<allocator<T>>,
        new_slot: Ptr<map_slot_type<K, V>>,
        old_slot: Ptr<map_slot_type<K, V>>,
    ) -> false_type
    where
        Ptr<pair<K, V>>: ConstructAtChunkSourceChunk<Ptr<pair<K, V>>, pair<K, V>, N, M, false>
            + ConstructAtChunkSourceChunk<Ptr<pair<K, V>>, pair<K, V>, N, M, false>,
        pair<K, V>: Destroy + Destroy,
    {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: false_type = rt::zeroed!(false_type);
        Self::emplace(new_slot);
        if is_relocatable.to_value_type::<false>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder(new_slot.value.p()).cast::<rt::c_void>(),
                old_slot.value.p().cast::<rt::c_void>(),
                size_of::<pair<K, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<T>>::construct_with_arg::<
                pair<K, V>,
                pair<K, V>,
                _,
                Ptr<pair<K, V>>,
                N,
                M,
                false,
            >(*alloc_, new_slot.mutable_value(), old_slot.mutable_value());
        } else {
            allocator_traits::<allocator<T>>::construct_with_arg::<_, pair<K, V>, _, _, N, M, false>(
                *alloc_,
                new_slot.value.p(),
                old_slot.value.p(),
            );
        }
        Self::destroy::<T>(alloc_, old_slot);
        is_relocatable
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_zone_allocator<const N: bool>(
        alloc_: Ptr<ZoneAllocator<pair<K, V>>>,
        new_slot: Ptr<map_slot_type<K, V>>,
        old_slot: Ptr<map_slot_type<K, V>>,
    ) -> false_type
    where
        Ptr<pair<K, V>>: ConstructAtChunkSourceChunk<Ptr<pair<K, V>>, pair<K, V>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<pair<K, V>>, pair<K, V>, 0, 0, false>,
    {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: false_type = rt::zeroed!(false_type);
        Self::emplace(new_slot);
        if is_relocatable.to_value_type::<N>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder(new_slot.value.p()).cast::<rt::c_void>(),
                old_slot.value.p().cast::<rt::c_void>(),
                size_of::<pair<K, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_with_arg::<
                pair<K, V>,
                pair<K, V>,
                _,
                Ptr<pair<K, V>>,
                0,
                0,
                false,
            >(alloc_, new_slot.mutable_value(), old_slot.mutable_value());
        } else {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_with_arg::<_, pair<K, V>, _, _, 0, 0, false>(
                alloc_,
                new_slot.value.p(),
                old_slot.value.p(),
            );
        }
        is_relocatable
    }
}

impl<V: Copy> map_slot_policy<string, V> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_string_pair(
        alloc_: Ptr<allocator<pair<string, V>>>,
        new_slot: Ptr<map_slot_type<string, V>>,
        old_slot: Ptr<map_slot_type<string, V>>,
    ) -> false_type
    where
        Ptr<pair<string, V>>: ConstructAtChunkSourceChunk<Ptr<pair<string, V>>, pair<string, V>, 0, 0, false>,
        pair<string, V>: Destroy + Destroy,
    {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: false_type = rt::zeroed!(false_type);
        Self::emplace(new_slot);
        if is_relocatable.to_value_type::<false>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder(new_slot.value.p()).cast::<rt::c_void>(),
                old_slot.value.p().cast::<rt::c_void>(),
                size_of::<pair<string, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<string, V>>>::construct_with_arg::<
                pair<string, V>,
                pair<string, V>,
                allocator<pair<string, V>>,
                Ptr<pair<string, V>>,
                0,
                0,
                false,
            >(*alloc_, new_slot.mutable_value(), old_slot.mutable_value());
        } else {
            allocator_traits::construct_string_move_allocator_ref(*alloc_, new_slot.value.p(), old_slot.value.p());
        }
        Self::destroy::<pair<string, V>>(alloc_, old_slot);
        is_relocatable
    }
}

#[cfg(feature = "v8")]
rt::forward!(map_slot_policy<u32, SmallVector<u8, 8>> as Element<map_slot_type<u32, SmallVector<u8, 8>>, pair<u32, SmallVector<u8, 8>>>: element(slot: Ptr<map_slot_type<u32, SmallVector<u8, 8>>>) -> Ptr<pair<u32, SmallVector<u8, 8>>> = Self::element_mut);

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, T: Copy, Args0: Copy, Args1: Copy>
    flat_hash_map::Construct<allocator<pair<K, V>>, K, V, K, T, Args0, Args1> for map_slot_policy<K, V>
where
    pair<K, V>: iterator::New<K, T, Args0, Args1> + iterator::New<K, T, Args0, Args1>,
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: Ptr<allocator<pair<K, V>>>,
        slot: Ptr<map_slot_type<K, V>>,
        args: Ptr<K>,
        args_2: Ptr<T>,
    ) {
        map_slot_policy::<K, V>::construct_ptr_allocator::<Args0, Args1, T>(alloc_, slot, args, args_2)
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, T: Copy, U: Copy, Args0: Copy, Args1: Copy>
    flat_hash_map::Construct<ZoneAllocator<pair<K, V>>, K, V, T, U, Args0, Args1> for map_slot_policy<K, V>
where
    pair<K, V>: iterator::New<T, U, Args0, Args1> + iterator::New<T, U, Args0, Args1>,
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: Ptr<ZoneAllocator<pair<K, V>>>,
        slot: Ptr<map_slot_type<K, V>>,
        args: Ptr<T>,
        args_2: Ptr<U>,
    ) {
        map_slot_policy::<K, V>::construct_ptr_zone_allocator::<Args0, Args1, T, U>(alloc_, slot, args, args_2)
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, T: Copy> ConstructAllocateOp<ZoneAllocator<pair<K, V>>, K, V, T, tuple_0, tuple_1<Ptr<T>>>
    for map_slot_policy<K, V>
where
    pair<K, V>: maglev_kna_map::New<T, Ptr<T>> + maglev_kna_map::New<T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: Ptr<ZoneAllocator<pair<K, V>>>,
        slot: Ptr<map_slot_type<K, V>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<T>>>,
        args_3: Ptr<tuple_0>,
    ) {
        map_slot_policy::<K, V>::construct_ptr_tuple_zone_allocator::<T>(alloc_, slot, args, args_2, args_3)
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, T: Copy> ConstructAllocateOp<allocator<pair<K, V>>, K, V, T, tuple_0, tuple_1<Ptr<T>>>
    for map_slot_policy<K, V>
where
    pair<K, V>: maglev_kna_map::New<T, Ptr<T>> + maglev_kna_map::New<T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: Ptr<allocator<pair<K, V>>>,
        slot: Ptr<map_slot_type<K, V>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<T>>>,
        args_3: Ptr<tuple_0>,
    ) {
        map_slot_policy::<K, V>::construct_ptr_tuple_allocator::<T>(alloc_, slot, args, args_2, args_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(map_slot_policy<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>> as ConstructAllocateOp<AllocatorStringPairFn, string, pair<Option<unsafe fn()>, Option<unsafe fn()>>, string, tuple_2<Ptr<Option<unsafe fn()>>, Ptr<Option<unsafe fn()>>>, tuple_1<Ptr<string>>>: construct(alloc_: Ptr<AllocatorStringPairFn>, slot: Ptr<map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>>, args: Ptr<piecewise_construct_t>, args_2: Ptr<tuple_1<Ptr<string>>>, args_3: Ptr<tuple_2<Ptr<Option<unsafe fn()>>, Ptr<Option<unsafe fn()>>>>) = Self::construct_ptr_fn);

#[cfg(feature = "v8")]
impl<T: Copy, K: Copy, V: Copy> DestroyWithAlloc<allocator<T>, map_slot_type<K, V>> for map_slot_policy<K, V>
where
    pair<K, V>: Destroy + Destroy,
{
    #[inline(always)]
    unsafe fn destroy(alloc_: Ptr<allocator<T>>, slot: Ptr<map_slot_type<K, V>>) -> false_type {
        map_slot_policy::<K, V>::destroy::<T>(alloc_, slot)
    }
}

#[cfg(feature = "v8")]
rt::forward!(map_slot_policy<BlockIndex, OptionalVariable> as DestroyWithAlloc<ZoneAllocator<pair<BlockIndex, OptionalVariable>>, map_slot_type<BlockIndex, OptionalVariable>>: destroy(alloc_: Ptr<ZoneAllocator<pair<BlockIndex, OptionalVariable>>>, slot: Ptr<map_slot_type<BlockIndex, OptionalVariable>>) -> false_type = Self::destroy_block_index);

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy> Transfer<allocator<pair<K, V>>, K, V, false> for map_slot_policy<K, V> {
    #[inline(always)]
    unsafe fn transfer(
        alloc_: Ptr<allocator<pair<K, V>>>,
        new_slot: Ptr<map_slot_type<K, V>>,
        old_slot: Ptr<map_slot_type<K, V>>,
    ) -> false_type {
        map_slot_policy::<K, V>::transfer_allocator(alloc_, new_slot, old_slot)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, K: Copy, V: Copy, const N: bool> Transfer<ZoneAllocator<T>, K, V, N> for map_slot_policy<K, V> {
    #[inline(always)]
    unsafe fn transfer(
        alloc_: Ptr<ZoneAllocator<T>>,
        new_slot: Ptr<map_slot_type<K, V>>,
        old_slot: Ptr<map_slot_type<K, V>>,
    ) -> false_type {
        map_slot_policy::<K, V>::transfer_ptr::<T, N>(alloc_, new_slot, old_slot)
    }
}

/// Variadic arguments hash function that ignore the rest of the arguments.
/// Useful for usage with policy traits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashElement<Hash, const IS_ABSL: bool, const SEED_SHIFT: usize> {
    pub seed: usize,
    pub _of: PhantomData<Hash>,
}

#[cfg(feature = "unittests")]
pub type HashElementString = HashElement<hash::Hash<DictionaryEntry<string>>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementOpIndex = HashElement<hash::Hash<pair<OpIndex, i32>>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementPhi = HashElement<hash::Hash<pair<Ptr<Phi>, Ptr<BasicBlock>>>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementValueNode = HashElement<hash::Hash<pair<Ptr<ValueNode>, Ptr<ValueNode>>>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementString_2 = HashElement<hash::Hash<V<String>>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementNone = HashElement<hash::Hash<V<None_>>, true, 0>;

#[cfg(feature = "torque_base")]
pub type HashElementUsize = HashElement<hashing::hash<pair<usize, Ptr<Symbol>>>, false, 8>;

impl<Hash: Copy> HashElement<Hash, true, 0> {
    #[inline]
    pub unsafe fn new(h: Hash, s: usize) -> Self { Self { seed: s, _of: PhantomData } }
}

impl<Hash: Copy> HashElement<Hash, false, 8> {
    #[inline]
    pub unsafe fn new(h: Hash, s: usize) -> Self { Self { seed: s >> 8, _of: PhantomData } }
}

#[cfg(feature = "v8")]
impl<T: Copy> HashElement<HashEqHash<Ptr<T>>, true, 0> {
    #[inline]
    pub unsafe fn call_ptr_ref(&self, key: Ptr<T>, p2: Ptr<Ptr<T>>) -> usize
    where
        HashEqHash<Ptr<T>>: HashWithSeed_2<T, Ptr<T>>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_hash_eq_hash::<_, _, T>(
            HashEqHash::<Ptr<T>> { _empty: 0, _of: PhantomData },
            key,
            self.seed,
        )
    }

    #[inline]
    pub unsafe fn call_ptr<U: Copy>(&self, key: Ptr<T>, p2: Ptr<Ptr<T>>, p3: Ptr<U>) -> usize
    where
        HashEqHash<Ptr<T>>: HashWithSeed_2<T, Ptr<T>>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_hash_eq_hash::<_, _, T>(
            HashEqHash::<Ptr<T>> { _empty: 0, _of: PhantomData },
            key,
            self.seed,
        )
    }

    #[inline]
    pub unsafe fn call<U: Copy, V: Copy>(&self, key: Ptr<U>) -> usize
    where
        HashEqHash<Ptr<T>>: HashWithSeed_2<U, Ptr<V>>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_hash_eq_hash::<_, _, V>(
            HashEqHash::<Ptr<T>> { _empty: 0, _of: PhantomData },
            key,
            self.seed,
        )
    }
}

#[cfg(feature = "v8")]
impl HashElement<StringHash, true, 0> {
    #[inline]
    pub unsafe fn call<K: Copy, T: Copy>(&self, key: T) -> usize
    where
        HashWithSeed: HashStringHash<T, K>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        <HashWithSeed as HashStringHash<T, K>>::hash(
            &rt::zeroed!(HashWithSeed),
            StringHash { _empty: 0 },
            key,
            self.seed,
        )
    }

    #[inline]
    pub unsafe fn call_2<K: Copy, T: Copy, U: Copy>(&self, key: T, p2: Ptr<K>, p3: Ptr<U>) -> usize
    where
        HashWithSeed: HashStringHash<T, K>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        <HashWithSeed as HashStringHash<T, K>>::hash(
            &rt::zeroed!(HashWithSeed),
            StringHash { _empty: 0 },
            key,
            self.seed,
        )
    }

    #[inline]
    pub unsafe fn call_ref<K: Copy, T: Copy>(&self, key: T, p2: Ptr<K>) -> usize
    where
        HashWithSeed: HashStringHash<T, K>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        <HashWithSeed as HashStringHash<T, K>>::hash(
            &rt::zeroed!(HashWithSeed),
            StringHash { _empty: 0 },
            key,
            self.seed,
        )
    }
}

impl<K: Copy> HashElement<hash::Hash<K>, true, 0> {
    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy>(&self, key: T, p2: Ptr<K>, p3: Ptr<U>) -> usize
    where
        HashWithSeed: Hash<K, T, hash::Hash<K>>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        <HashWithSeed as Hash<K, T, hash::Hash<K>>>::hash(
            &rt::zeroed!(HashWithSeed),
            hash::Hash::<K> { _empty: 0, _of: PhantomData },
            key,
            self.seed,
        )
    }

    #[inline]
    pub unsafe fn call<T: Copy>(&self, key: T) -> usize
    where
        HashWithSeed: Hash<K, T, hash::Hash<K>>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        <HashWithSeed as Hash<K, T, hash::Hash<K>>>::hash(
            &rt::zeroed!(HashWithSeed),
            hash::Hash::<K> { _empty: 0, _of: PhantomData },
            key,
            self.seed,
        )
    }

    #[inline]
    pub unsafe fn call_ref<T: Copy>(&self, key: T, p2: Ptr<K>) -> usize
    where
        MixingHashState: HashWithSeedWithValue<T, K>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash(hash::Hash::<K> { _empty: 0, _of: PhantomData }, key, self.seed)
    }
}

#[cfg(feature = "v8")]
impl HashElement<ObjectHasher, false, 8> {
    #[inline]
    pub unsafe fn call<T: Copy>(self, key: Tagged<T>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(key.base.base)) ^ self.seed
    }
}

impl<Hash: Copy> NewWithValue<Hash> for HashElement<Hash, true, 0> {
    #[inline(always)]
    unsafe fn new(h: Hash, s: usize) -> Self { HashElement::<Hash, true, 0>::new(h, s) }
}

impl<Hash: Copy> NewWithValue<Hash> for HashElement<Hash, false, 8> {
    #[inline(always)]
    unsafe fn new(h: Hash, s: usize) -> Self { HashElement::<Hash, false, 8>::new(h, s) }
}

#[cfg(feature = "v8")]
pub trait HashStringHash<T, T_2>: Sized {
    unsafe fn hash(&self, hasher: StringHash, value: T, seed: usize) -> usize;
}

pub trait Hash<T, U, Hasher>: Sized {
    unsafe fn hash(&self, hasher: Hasher, value: U, seed: usize) -> usize;
}

#[cfg(feature = "v8")]
impl<T: Copy> CallWithHeapObjectHeader<Ptr<T>, Ptr<T>, Ptr<Ptr<T>>> for HashElement<HashEqHash<Ptr<T>>, true, 0>
where
    HashEqHash<Ptr<T>>: HashWithSeed_2<T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn call(&self, key: Ptr<T>, p2: Ptr<Ptr<T>>) -> usize {
        HashElement::<HashEqHash<Ptr<T>>, true, 0>::call_ptr_ref(self, key, p2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> CallWithHeapObjectHeaderConst<Ptr<T>, Ptr<T>, U, Ptr<Ptr<T>>, Ptr<U>>
    for HashElement<HashEqHash<Ptr<T>>, true, 0>
where
    HashEqHash<Ptr<T>>: HashWithSeed_2<T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn call(&self, key: Ptr<T>, p2: Ptr<Ptr<T>>, p3: Ptr<U>) -> usize {
        HashElement::<HashEqHash<Ptr<T>>, true, 0>::call_ptr::<U>(self, key, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl<U: Copy, V: Copy, T: Copy> Call<Ptr<U>, Ptr<V>> for HashElement<HashEqHash<Ptr<T>>, true, 0>
where
    HashEqHash<Ptr<T>>: HashWithSeed_2<U, Ptr<V>>,
{
    #[inline(always)]
    unsafe fn call(&self, key: Ptr<U>) -> usize { HashElement::<HashEqHash<Ptr<T>>, true, 0>::call::<U, V>(self, key) }
}

#[cfg(feature = "v8")]
impl<T: Copy, K: Copy> Call<T, K> for HashElement<StringHash, true, 0>
where
    HashWithSeed: HashStringHash<T, K>,
{
    #[inline(always)]
    unsafe fn call(&self, key: T) -> usize { HashElement::<StringHash, true, 0>::call::<K, T>(self, key) }
}

#[cfg(feature = "v8")]
impl<T: Copy, K: Copy, U: Copy> CallWithHeapObjectHeaderConst<T, K, U, Ptr<K>, Ptr<U>>
    for HashElement<StringHash, true, 0>
where
    HashWithSeed: HashStringHash<T, K>,
{
    #[inline(always)]
    unsafe fn call(&self, key: T, p2: Ptr<K>, p3: Ptr<U>) -> usize {
        HashElement::<StringHash, true, 0>::call_2::<K, T, U>(self, key, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, K: Copy> CallWithHeapObjectHeader<T, K, Ptr<K>> for HashElement<StringHash, true, 0>
where
    HashWithSeed: HashStringHash<T, K>,
{
    #[inline(always)]
    unsafe fn call(&self, key: T, p2: Ptr<K>) -> usize {
        HashElement::<StringHash, true, 0>::call_ref::<K, T>(self, key, p2)
    }
}

impl<T: Copy, K: Copy, U: Copy> CallWithHeapObjectHeaderConst<T, K, U, Ptr<K>, Ptr<U>>
    for HashElement<hash::Hash<K>, true, 0>
where
    HashWithSeed: Hash<K, T, hash::Hash<K>>,
{
    #[inline(always)]
    unsafe fn call(&self, key: T, p2: Ptr<K>, p3: Ptr<U>) -> usize {
        HashElement::<hash::Hash<K>, true, 0>::call_2::<T, U>(self, key, p2, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(HashElement<hash::Hash<FastTypeIdType>, true, 0> as Call<FastTypeIdType, FastTypeIdType>: call(&self, key: FastTypeIdType) -> usize = Self::call::<FastTypeIdType>);

impl<T: Copy> Call<Ptr<T>, T> for HashElement<hash::Hash<T>, true, 0>
where
    HashWithSeed: Hash<T, Ptr<T>, hash::Hash<T>>,
{
    #[inline(always)]
    unsafe fn call(&self, key: Ptr<T>) -> usize { HashElement::<hash::Hash<T>, true, 0>::call::<Ptr<T>>(self, key) }
}

rt::forward!(HashElement<hash::Hash<i32>, true, 0> as Call<i32, i32>: call(&self, key: i32) -> usize = Self::call::<i32>);

impl<T: Copy, U: Copy> Call<pair<T, U>, pair<T, U>> for HashElement<hash::Hash<pair<T, U>>, true, 0>
where
    MixingHashState: HashWithSeedWithValue<pair<T, U>, pair<T, U>>,
{
    #[inline(always)]
    unsafe fn call(&self, key: pair<T, U>) -> usize {
        HashElement::<hash::Hash<pair<T, U>>, true, 0>::call::<pair<T, U>>(self, key)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(HashElement<hash::Hash<u8>, true, 0> as Call<u8, u8>: call(&self, key: u8) -> usize = Self::call::<u8>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<hash::Hash<u32>, true, 0> as Call<u32, u32>: call(&self, key: u32) -> usize = Self::call::<u32>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<hash::Hash<usize>, true, 0> as Call<usize, usize>: call(&self, key: usize) -> usize = Self::call::<usize>);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<hash::Hash<u16>, true, 0> as Call<u16, u16>: call(&self, key: u16) -> usize = Self::call::<u16>);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<hash::Hash<SnapshotScopeId>, true, 0> as Call<SnapshotScopeId, SnapshotScopeId>: call(&self, key: SnapshotScopeId) -> usize = Self::call::<SnapshotScopeId>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<hash::Hash<WasmCodePointer>, true, 0> as Call<WasmCodePointer, WasmCodePointer>: call(&self, key: WasmCodePointer) -> usize = Self::call::<WasmCodePointer>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<hash::Hash<BlockIndex>, true, 0> as Call<BlockIndex, BlockIndex>: call(&self, key: BlockIndex) -> usize = Self::call::<BlockIndex>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<hash::Hash<OpIndex>, true, 0> as Call<OpIndex, OpIndex>: call(&self, key: OpIndex) -> usize = Self::call::<OpIndex>);

#[cfg(feature = "v8")]
impl<T: Copy> Call<V<T>, V<T>> for HashElement<hash::Hash<V<T>>, true, 0> {
    #[inline(always)]
    unsafe fn call(&self, key: V<T>) -> usize { HashElement::<hash::Hash<V<T>>, true, 0>::call::<V<T>>(self, key) }
}

#[cfg(feature = "v8")]
rt::forward!(HashElement<hash::Hash<ObjectField>, true, 0> as Call<ObjectField, ObjectField>: call(&self, key: ObjectField) -> usize = Self::call::<ObjectField>);

impl<T: Copy, K: Copy> CallWithHeapObjectHeader<T, K, Ptr<K>> for HashElement<hash::Hash<K>, true, 0>
where
    MixingHashState: HashWithSeedWithValue<T, K>,
{
    #[inline(always)]
    unsafe fn call(&self, key: T, p2: Ptr<K>) -> usize {
        HashElement::<hash::Hash<K>, true, 0>::call_ref::<T>(self, key, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(HashElement<hash::Hash<u8>, true, 0> as Call<i8, i8>: call(&self, key: i8) -> usize = Self::call_u8);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<hash::Hash<u32>, true, 0> as Call<i32, i32>: call(&self, key: i32) -> usize = Self::call_u32);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<StateHash, false, 8> as CallWithHeapObjectHeader<Ptr<DFAState>, Ptr<DFAState>, Ptr<Ptr<DFAState>>>: call(&self, key: Ptr<DFAState>, p2: Ptr<Ptr<DFAState>>) -> usize = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<StateHash, false, 8> as Call<Ptr<DFAState>, Ptr<DFAState>>: call(&self, key: Ptr<DFAState>) -> usize = Self::call_state_hash);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<PrefilterHash, false, 8> as CallWithHeapObjectHeader<Ptr<Prefilter>, Ptr<Prefilter>, Ptr<Ptr<Prefilter>>>: call(&self, key: Ptr<Prefilter>, p2: Ptr<Ptr<Prefilter>>) -> usize = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<PrefilterHash, false, 8> as Call<Ptr<Prefilter>, Ptr<Prefilter>>: call(&self, key: Ptr<Prefilter>) -> usize = Self::call_prefilter_hash);
#[cfg(feature = "v8")]
rt::forward!(HashElement<hashing::hash<Ptr<BasePage>>, false, 8> as CallWithHeapObjectHeaderConst<Ptr<BasePage>, Ptr<BasePage>, isize, Ptr<Ptr<BasePage>>, Ptr<isize>>: call(&self, key: Ptr<BasePage>, p2: Ptr<Ptr<BasePage>>, p3: Ptr<isize>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(HashElement<hashing::hash<Ptr<BasePage>>, false, 8> as Call<Ptr<BasePage>, Ptr<BasePage>>: call(&self, key: Ptr<BasePage>) -> usize = Self::call_base_page);
#[cfg(feature = "torque_base")]
rt::forward!(HashElementUsize as CallWithHeapObjectHeaderConst<Ptr<pair<usize, Ptr<Symbol>>>, pair<usize, Ptr<Symbol>>, SetItem, Ptr<pair<usize, Ptr<Symbol>>>, Ptr<SetItem>>: call(&self, key: Ptr<pair<usize, Ptr<Symbol>>>, p2: Ptr<pair<usize, Ptr<Symbol>>>, p3: Ptr<SetItem>) -> usize = Self::call);
#[cfg(feature = "torque_base")]
rt::forward!(HashElementUsize as Call<Ptr<pair<usize, Ptr<Symbol>>>, pair<usize, Ptr<Symbol>>>: call(&self, key: Ptr<pair<usize, Ptr<Symbol>>>) -> usize = Self::call_usize);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashMutablePage, false, 8> as CallMutablePage<Ptr<MutablePage>, unique_ptr<TypedSlots, default_delete<TypedSlots>>, Ptr<Ptr<MutablePage>>, Ptr<unique_ptr<TypedSlots, default_delete<TypedSlots>>>>: call(self, key: Ptr<MutablePage>, p2: Ptr<Ptr<MutablePage>>, p3: Ptr<unique_ptr<TypedSlots, default_delete<TypedSlots>>>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashMutablePage, false, 8> as Call<Ptr<MutablePage>, Ptr<MutablePage>>: call(self, key: Ptr<MutablePage>) -> usize = Self::call_mutable_page);
#[cfg(feature = "torque_base")]
rt::forward!(HashElement<hashing::hash<Item>, false, 8> as CallWithHeapObjectHeader<Ptr<Item>, Item, Ptr<Item>>: call(&self, key: Ptr<Item>, p2: Ptr<Item>) -> usize = Self::call);
#[cfg(feature = "torque_base")]
rt::forward!(HashElement<hashing::hash<Item>, false, 8> as Call<Ptr<Item>, Item>: call(&self, key: Ptr<Item>) -> usize = Self::call_item);

#[cfg(feature = "v8")]
impl<T: Copy> Call<Tagged<T>, Tagged<T>> for HashElement<ObjectHasher, false, 8> {
    #[inline(always)]
    unsafe fn call(&self, key: Tagged<T>) -> usize { HashElement::<ObjectHasher, false, 8>::call::<T>(*self, key) }
}

#[cfg(feature = "v8")]
rt::forward!(HashElement<ObjectHasher, false, 8> as CallMutablePage<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>, Ptr<TaggedHeapObject>, Ptr<SmallVector<TaggedHeapObject, 1>>>: call(self, key: TaggedHeapObject, p2: Ptr<TaggedHeapObject>, p3: Ptr<SmallVector<TaggedHeapObject, 1>>) -> usize = Self::call_heap_object);
#[cfg(feature = "v8")]
rt::forward!(HashElement<ObjectHasher, false, 8> as Call<TaggedHeapObject, TaggedHeapObject>: call(self, key: TaggedHeapObject) -> usize = Self::call_object_hasher_heap_object);
#[cfg(feature = "v8")]
rt::forward!(HashElement<ObjectHasher, false, 8> as CallString<Tagged<String>, Ptr<Tagged<String>>>: call(self, key: Tagged<String>, p2: Ptr<Tagged<String>>) -> usize = Self::call_string);
#[cfg(feature = "v8")]
rt::forward!(HashElement<ObjectHasher, false, 8> as CallString<TaggedUnion<UnionCppGCManagedBase>, Ptr<TaggedUnion<UnionCppGCManagedBase>>>: call(self, key: TaggedUnion<UnionCppGCManagedBase>, p2: Ptr<TaggedUnion<UnionCppGCManagedBase>>) -> usize = Self::call_js_object);
#[cfg(feature = "v8")]
rt::forward!(HashElement<ObjectHasher, false, 8> as Call<TaggedUnion<UnionCppGCManagedBase>, TaggedUnion<UnionCppGCManagedBase>>: call(self, key: TaggedUnion<UnionCppGCManagedBase>) -> usize = Self::call_object_hasher_js_object);

/// No arguments function hash function for a specific key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey<Hash, Key, const IS_ABSL: bool, const SEED_SHIFT: usize, T = Key> {
    pub key: T,
    pub _of: PhantomData<(Hash, Key)>,
}

#[cfg(feature = "v8")]
pub type HashKeyHeapObjectHeader = HashKey<HashEqHash<Ptr<HeapObjectHeader>>, Ptr<HeapObjectHeader>, true, 0>;

#[cfg(feature = "redline")]
pub type HashKeyBinding = HashKey<HashEqHash<Ptr<Binding>>, Ptr<Binding>, true, 0>;

#[cfg(feature = "redline")]
pub type HashKeyNode = HashKey<HashEqHash<Ptr<Node>>, Ptr<Node>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAstRawString = HashKey<HashEqHash<Ptr<AstRawString>>, Ptr<AstRawString>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInstruction = HashKey<HashEqHash<Ptr<Instruction>>, Ptr<Instruction>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAllocateOp = HashKey<HashEqHash<Ptr<AllocateOp>>, Ptr<AllocateOp>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyPackNode = HashKey<HashEqHash<Ptr<PackNode>>, Ptr<PackNode>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBasicBlock = HashKey<HashEqHash<Ptr<BasicBlock>>, Ptr<BasicBlock>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyNodeBase = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<NodeBase>, true, 0>;

#[cfg(feature = "unittests")]
pub type HashKeyDFAState = HashKey<HashEqHash<Ptr<DFAState>>, Ptr<DFAState>, true, 0>;

#[cfg(feature = "unittests")]
pub type HashKeyRegexp = HashKey<HashEqHash<Ptr<Regexp>>, Ptr<Regexp>, true, 0>;

#[cfg(feature = "redline")]
pub type HashKeyScope = HashKey<HashEqHash<Ptr<Scope>>, Ptr<Scope>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyIsolate = HashKey<HashEqHash<Ptr<Isolate>>, Ptr<Isolate>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyNormalPage = HashKey<HashEqHash<Ptr<NormalPage>>, Ptr<NormalPage>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBlock = HashKey<HashEqHash<Ptr<Block>>, Ptr<Block>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyDeoptFrame = HashKey<HashEqHash<Ptr<DeoptFrame>>, Ptr<DeoptFrame>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInlinedAllocation = HashKey<HashEqHash<Ptr<InlinedAllocation>>, Ptr<InlinedAllocation>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadTaggedField = HashKey<HashEqHash<Ptr<LoadTaggedField>>, Ptr<LoadTaggedField>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAbort = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Abort>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAllocateElementsArray = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<AllocateElementsArray>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAllocationBlock = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<AllocationBlock>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyArgumentsElements = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ArgumentsElements>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyArgumentsLength = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ArgumentsLength>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAssertInt32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<AssertInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAssertPeeled = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<AssertPeeled>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAssertRangeFloat64 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<AssertRangeFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAssertRangeInt32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<AssertRangeInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAssumeMap = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<AssumeMap>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAssumeType = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<AssumeType>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBigIntBinaryOperation = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BigIntBinaryOperation>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBigIntCompare = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BigIntCompare>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBigIntNegate = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BigIntNegate>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfFloat64Compare = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BranchIfFloat64Compare>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfFloat64IsHole = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BranchIfFloat64IsHole>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfFloat64IsUndefinedOrHole =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BranchIfFloat64IsUndefinedOrHole>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfFloat64ToBooleanTrue =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BranchIfFloat64ToBooleanTrue>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfHoleyFloat64ToBooleanTrue =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BranchIfHoleyFloat64ToBooleanTrue>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfInt32BitwiseAndNonZero =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BranchIfInt32BitwiseAndNonZero>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfInt32Compare = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BranchIfInt32Compare>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfInt32ToBooleanTrue =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BranchIfInt32ToBooleanTrue>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfIntPtrToBooleanTrue =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BranchIfIntPtrToBooleanTrue>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfJSReceiver = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BranchIfJSReceiver>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfReferenceEqual = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BranchIfReferenceEqual>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfRootConstant = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BranchIfRootConstant>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfSmi = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BranchIfSmi>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfToBooleanTrue = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BranchIfToBooleanTrue>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfTypedArrayBounds = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BranchIfTypedArrayBounds>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfUint32Compare = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BranchIfUint32Compare>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfUndefinedOrNull = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BranchIfUndefinedOrNull>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfUndetectable = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BranchIfUndetectable>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBuiltinStringFromCharCode = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BuiltinStringFromCharCode>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCall = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<maglev_ir::Call>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCallBuiltin = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CallBuiltin>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCallForwardVarargs = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CallForwardVarargs>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCallKnownApiFunction = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CallKnownApiFunction>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCallKnownBuiltin = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CallKnownBuiltin>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCallKnownJSFunction = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CallKnownJSFunction>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCallRuntime = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CallRuntime>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCallSelf = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CallSelf>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCallWithArrayLike = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CallWithArrayLike>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCallWithSpread = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CallWithSpread>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyChangeFloat64ToHoleyFloat64 =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ChangeFloat64ToHoleyFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyChangeInt32ToFloat64 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ChangeInt32ToFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyChangeInt32ToHoleyFloat64 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ChangeInt32ToHoleyFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyChangeIntPtrToFloat64 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ChangeIntPtrToFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyChangeUint32ToFloat64 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ChangeUint32ToFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyChangeUint32ToHoleyFloat64 =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ChangeUint32ToHoleyFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckCacheIndicesNotCleared =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckCacheIndicesNotCleared>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckConstructResult = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckConstructResult>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckDerivedConstructResult =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckDerivedConstructResult>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckDetectableCallable = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckDetectableCallable>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckDynamicValue = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckDynamicValue>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckFloat64IsSmi = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckFloat64IsSmi>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckFloat64SameValue = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckFloat64SameValue>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckHeapObject = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckHeapObject>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckHoleyFloat64IsSmi = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckHoleyFloat64IsSmi>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckHoleyFloat64NotHoleOrUndefined =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckHoleyFloat64NotHoleOrUndefined>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckHomomorphicMap = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckHomomorphicMap>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckInstanceType = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckInstanceType>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckInt32Condition = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckInt32Condition>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckInt32IsSmi = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckInt32IsSmi>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckIntPtrIsSmi = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckIntPtrIsSmi>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckJSDataViewBounds = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckJSDataViewBounds>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckJSReceiverOrNullOrUndefined =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckJSReceiverOrNullOrUndefined>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckMaglevType = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckMaglevType>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckMaps = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckMaps>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckMapsWithAlreadyLoadedMap =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckMapsWithAlreadyLoadedMap>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckMapsWithMigration = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckMapsWithMigration>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckMapsWithMigrationAndDeopt =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckMapsWithMigrationAndDeopt>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckNotHole = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckNotHole>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckNotUndefined = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckNotUndefined>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckNumber = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckNumber>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckSmi = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckSmi>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckString = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckString>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckStringOrOddball = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckStringOrOddball>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckStringOrStringWrapper =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckStringOrStringWrapper>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckSymbol = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckSymbol>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckTypedArrayBounds = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckTypedArrayBounds>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckTypedArrayValid = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckTypedArrayValid>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckUint32IsSmi = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckUint32IsSmi>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckValue = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckValue>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckValueEqualsInt32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckValueEqualsInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckValueEqualsString = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckValueEqualsString>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedFloat64ToInt32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedFloat64ToInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedFloat64ToSmiSizedInt32 =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedFloat64ToSmiSizedInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedFloat64ToUint32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedFloat64ToUint32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedHoleyFloat64ToFloat64 =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedHoleyFloat64ToFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedHoleyFloat64ToInt32 =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedHoleyFloat64ToInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedHoleyFloat64ToSmiSizedInt32 =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedHoleyFloat64ToSmiSizedInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedHoleyFloat64ToUint32 =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedHoleyFloat64ToUint32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedInt32ToUint32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedInt32ToUint32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedIntPtrToInt32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedIntPtrToInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedIntPtrToUint32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedIntPtrToUint32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedInternalizedString = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedInternalizedString>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedNumberOrOddballToFloat64 =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedNumberOrOddballToFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedNumberOrOddballToHoleyFloat64 =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedNumberOrOddballToHoleyFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedNumberOrOddballToUint8Clamped =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedNumberOrOddballToUint8Clamped>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedNumberToFloat64 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedNumberToFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedNumberToInt32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedNumberToInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedObjectToIndex = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedObjectToIndex>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedSmiDecrement = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedSmiDecrement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedSmiIncrement = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedSmiIncrement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedSmiSizedInt32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedSmiSizedInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedSmiTagFloat64 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedSmiTagFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedSmiTagHoleyFloat64 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedSmiTagHoleyFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedSmiTagInt32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedSmiTagInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedSmiTagIntPtr = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedSmiTagIntPtr>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedSmiTagUint32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedSmiTagUint32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedSmiUntag = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedSmiUntag>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedUint32ToInt32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckedUint32ToInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckpointedJump = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CheckpointedJump>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyConsStringMap = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ConsStringMap>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyConstantGapMove = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ConstantGapMove>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyConstruct = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<maglev_ir::Construct>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyConstructForwardVarargs = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ConstructForwardVarargs>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyConstructWithSpread = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ConstructWithSpread>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyConvertHoleToUndefined = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ConvertHoleToUndefined>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyConvertReceiver = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ConvertReceiver>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCreateArrayLiteral = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CreateArrayLiteral>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCreateClosure = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CreateClosure>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCreateFastArrayElements = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CreateFastArrayElements>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCreateFunctionContext = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CreateFunctionContext>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCreateObjectLiteral = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CreateObjectLiteral>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCreateRegExpLiteral = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CreateRegExpLiteral>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCreateShallowArrayLiteral = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CreateShallowArrayLiteral>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCreateShallowObjectLiteral =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<CreateShallowObjectLiteral>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyDead = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Dead>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyDeadValue = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<DeadValue>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyDebugBreak = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<DebugBreak>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyDefineKeyedOwnGeneric = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<DefineKeyedOwnGeneric>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyDefineNamedOwnGeneric = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<DefineNamedOwnGeneric>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyDeleteProperty = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<DeleteProperty>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyDeopt = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Deopt>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyEnsureWritableFastElements =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<EnsureWritableFastElements>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyExtendPropertiesBackingStore =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ExtendPropertiesBackingStore>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFastCreateClosure = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<FastCreateClosure>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Abs = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64Abs>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Add = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64Add>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Compare = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64Compare>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Constant = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64Constant>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64CountLeadingZeros = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64CountLeadingZeros>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Divide = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64Divide>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Exponentiate = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64Exponentiate>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Ieee754Binary = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64Ieee754Binary>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Ieee754Unary = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64Ieee754Unary>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Max = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64Max>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Min = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64Min>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Modulus = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64Modulus>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Multiply = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64Multiply>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Negate = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64Negate>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Round = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64Round>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64RoundToFloat32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64RoundToFloat32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64SameValue = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64SameValue>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64SpeculateSafeAdd = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64SpeculateSafeAdd>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Sqrt = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64Sqrt>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Subtract = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64Subtract>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64ToBoolean = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64ToBoolean>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64ToSilencedFloat64 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64ToSilencedFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64ToString = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64ToString>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64ToTagged = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64ToTagged>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64ToUint8Clamped = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Float64ToUint8Clamped>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyForInNext = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ForInNext>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyForInPrepare = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ForInPrepare>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFulfillPromise = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<FulfillPromise>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFunctionEntryStackCheck = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<FunctionEntryStackCheck>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGapMove = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GapMove>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGeneratorRestoreRegister = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GeneratorRestoreRegister>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGeneratorStore = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GeneratorStore>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericAdd = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericAdd>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericBitwiseAnd = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericBitwiseAnd>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericBitwiseNot = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericBitwiseNot>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericBitwiseOr = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericBitwiseOr>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericBitwiseXor = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericBitwiseXor>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericDecrement = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericDecrement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericDivide = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericDivide>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericEqual = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericEqual>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericExponentiate = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericExponentiate>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericGreaterThan = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericGreaterThan>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericGreaterThanOrEqual = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericGreaterThanOrEqual>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericIncrement = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericIncrement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericLessThan = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericLessThan>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericLessThanOrEqual = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericLessThanOrEqual>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericModulus = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericModulus>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericMultiply = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericMultiply>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericNegate = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericNegate>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericShiftLeft = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericShiftLeft>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericShiftRight = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericShiftRight>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericShiftRightLogical = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericShiftRightLogical>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericStrictEqual = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericStrictEqual>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericSubtract = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GenericSubtract>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGetContinuationPreservedEmbedderData =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GetContinuationPreservedEmbedderData>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGetIterator = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GetIterator>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGetKeyedGeneric = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GetKeyedGeneric>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGetSecondReturnedValue = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GetSecondReturnedValue>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGetTemplateObject = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<GetTemplateObject>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyHandleNoHeapWritesInterrupt =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<HandleNoHeapWritesInterrupt>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyHasInPrototypeChain = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<HasInPrototypeChain>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyHeapConstant = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<HeapConstant>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyHoleyFloat64Constant = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<HoleyFloat64Constant>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyHoleyFloat64IsUndefinedOrHole =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<HoleyFloat64IsUndefinedOrHole>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyHoleyFloat64ToTagged = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<HoleyFloat64ToTagged>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyIdentity = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Identity>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInitialValue = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<InitialValue>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32AbsWithOverflow = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32AbsWithOverflow>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32Add = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32Add>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32AddWithOverflow = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32AddWithOverflow>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32BitwiseAnd = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32BitwiseAnd>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32BitwiseNot = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32BitwiseNot>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32BitwiseOr = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32BitwiseOr>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32BitwiseXor = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32BitwiseXor>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32Compare = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32Compare>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32Constant = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32Constant>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32CountLeadingZeros = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32CountLeadingZeros>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32Decrement = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32Decrement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32DecrementWithOverflow =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32DecrementWithOverflow>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32Divide = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32Divide>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32DivideWithOverflow = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32DivideWithOverflow>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32Increment = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32Increment>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32IncrementWithOverflow =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32IncrementWithOverflow>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32ModulusWithOverflow = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32ModulusWithOverflow>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32Multiply = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32Multiply>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32MultiplyOverflownBits =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32MultiplyOverflownBits>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32MultiplyWithOverflow = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32MultiplyWithOverflow>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32NegateWithOverflow = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32NegateWithOverflow>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32ShiftLeft = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32ShiftLeft>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32ShiftRight = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32ShiftRight>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32ShiftRightLogical = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32ShiftRightLogical>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32Subtract = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32Subtract>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32SubtractWithOverflow = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32SubtractWithOverflow>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32ToBoolean = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32ToBoolean>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32ToNumber = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32ToNumber>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32ToString = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32ToString>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32ToUint8Clamped = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Int32ToUint8Clamped>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyIntPtrConstant = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<IntPtrConstant>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyIntPtrToBoolean = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<IntPtrToBoolean>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyIntPtrToNumber = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<IntPtrToNumber>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyJump = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Jump>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyJumpLoop = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<JumpLoop>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadContextSlot = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadContextSlot>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadContextSlotNoCells = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadContextSlotNoCells>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadDataViewByteLength = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadDataViewByteLength>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadDataViewDataPointer = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadDataViewDataPointer>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadDictionaryField = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadDictionaryField>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadDoubleConstantTypedArrayElement =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadDoubleConstantTypedArrayElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadDoubleDataViewElement = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadDoubleDataViewElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadDoubleTypedArrayElement =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadDoubleTypedArrayElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadEnumCacheLength = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadEnumCacheLength>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadFixedArrayElement = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadFixedArrayElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadFixedDoubleArrayElement =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadFixedDoubleArrayElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadFloat64 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadGlobal = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadGlobal>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadHoleyFixedDoubleArrayElement =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadHoleyFixedDoubleArrayElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadInt32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadInt32DataViewElement = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadInt32DataViewElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadNamedFromSuperGeneric = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadNamedFromSuperGeneric>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadNamedGeneric = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadNamedGeneric>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadSignedIntConstantTypedArrayElement =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadSignedIntConstantTypedArrayElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadSignedIntTypedArrayElement =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadSignedIntTypedArrayElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadTaggedField_2 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadTaggedField>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadTaggedFieldByFieldIndex =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadTaggedFieldByFieldIndex>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadTypedArrayLength = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadTypedArrayLength>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadUint32DataViewElement = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadUint32DataViewElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadUnsignedIntConstantTypedArrayElement =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadUnsignedIntConstantTypedArrayElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadUnsignedIntTypedArrayElement =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LoadUnsignedIntTypedArrayElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLogicalNot = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<LogicalNot>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyMajorGCForCompilerTesting = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<MajorGCForCompilerTesting>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyMapPrototypeGet = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<MapPrototypeGet>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyMapPrototypeGetInt32Key = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<MapPrototypeGetInt32Key>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyMaybeGrowFastElements = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<MaybeGrowFastElements>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyMigrateMapIfNeeded = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<MigrateMapIfNeeded>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyNewConsString = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<NewConsString>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyNumberToString = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<NumberToString>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyObjectIsArray = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ObjectIsArray>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyProcessWasmArgument = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ProcessWasmArgument>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyReduceInterruptBudgetForLoop =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ReduceInterruptBudgetForLoop>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyReduceInterruptBudgetForReturn =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ReduceInterruptBudgetForReturn>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyRegisterInput = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<RegisterInput>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyRestLength = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<RestLength>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyRetain = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Retain>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyReturn = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Return>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyReturnedValue = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ReturnedValue>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyRootConstant = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<RootConstant>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeySetContinuationPreservedEmbedderData =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<SetContinuationPreservedEmbedderData>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeySetKeyedGeneric = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<SetKeyedGeneric>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeySetNamedGeneric = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<SetNamedGeneric>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeySetPendingMessage = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<SetPendingMessage>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeySetPrototypeHas = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<SetPrototypeHas>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeySmiConstant = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<SmiConstant>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeySmiToString = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<SmiToString>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreContextSlotWithWriteBarrier =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreContextSlotWithWriteBarrier>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreDoubleConstantTypedArrayElement =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreDoubleConstantTypedArrayElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreDoubleDataViewElement =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreDoubleDataViewElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreDoubleTypedArrayElement =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreDoubleTypedArrayElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreFixedArrayElementNoWriteBarrier =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreFixedArrayElementNoWriteBarrier>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreFixedArrayElementWithWriteBarrier =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreFixedArrayElementWithWriteBarrier>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreFixedDoubleArrayElement =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreFixedDoubleArrayElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreFixedDoubleArrayHole = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreFixedDoubleArrayHole>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreFixedHoleyDoubleArrayElement =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreFixedHoleyDoubleArrayElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreFloat64 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreFloat64ContextCell = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreFloat64ContextCell>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreGlobal = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreGlobal>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreInArrayLiteralGeneric =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreInArrayLiteralGeneric>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreInt32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreInt32ContextCell = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreInt32ContextCell>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreInt32DataViewElement = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreInt32DataViewElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreIntConstantTypedArrayElement =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreIntConstantTypedArrayElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreIntTypedArrayElement = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreIntTypedArrayElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreMap = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreMap>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreSmiContextCell = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreSmiContextCell>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreTaggedFieldNoWriteBarrier =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreTaggedFieldNoWriteBarrier>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreTaggedFieldWithWriteBarrier =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreTaggedFieldWithWriteBarrier>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreTrustedPointerFieldWithWriteBarrier =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StoreTrustedPointerFieldWithWriteBarrier>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStringAt = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StringAt>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStringConcat = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StringConcat>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStringEqual = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StringEqual>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStringIndexOf = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StringIndexOf>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStringLength = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StringLength>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStringLocaleCompareIntl = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StringLocaleCompareIntl>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStringSlice = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StringSlice>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStringSubstring = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<StringSubstring>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeySwitch = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Switch>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTaggedCountLeadingZeros = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TaggedCountLeadingZeros>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTaggedEqual = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TaggedEqual>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTaggedIndexConstant = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TaggedIndexConstant>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTaggedNotEqual = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TaggedNotEqual>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTestInstanceOf = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TestInstanceOf>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTestTypeOf = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TestTypeOf>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTestUndetectable = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TestUndetectable>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyThrow = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Throw>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyThrowIfNotCallable = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ThrowIfNotCallable>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyThrowIfNotSuperConstructor =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ThrowIfNotSuperConstructor>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyThrowReferenceErrorIfTdzHole =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ThrowReferenceErrorIfTdzHole>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyThrowSuperAlreadyCalledIfNotTdzHole =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyThrowSuperNotCalledIfTdzHole =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ThrowSuperNotCalledIfTdzHole>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyToBoolean = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ToBoolean>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyToBooleanLogicalNot = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ToBooleanLogicalNot>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyToName = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ToName>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyToNumberOrNumeric = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ToNumberOrNumeric>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyToObject = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ToObject>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyToString = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<ToString>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTransitionAndStoreArrayElement =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TransitionAndStoreArrayElement>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTransitionElementsKind = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TransitionElementsKind>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTransitionElementsKindOrCheckMap =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TransitionElementsKindOrCheckMap>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTrap = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Trap>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTruncateCheckedNumberAsSafeIntToInt32 =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TruncateCheckedNumberAsSafeIntToInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTruncateCheckedNumberOrOddballToInt32 =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TruncateCheckedNumberOrOddballToInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTruncateFloat64AsSafeIntToInt32 =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TruncateFloat64AsSafeIntToInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTruncateFloat64ToInt32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TruncateFloat64ToInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTruncateHoleyFloat64AsSafeIntToInt32 =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TruncateHoleyFloat64AsSafeIntToInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTruncateHoleyFloat64ToInt32 =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TruncateHoleyFloat64ToInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTruncateUint32ToInt32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TruncateUint32ToInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTruncateUnsafeNumberAsSafeIntToInt32 =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TruncateUnsafeNumberAsSafeIntToInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTruncateUnsafeNumberOrOddballToInt32 =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TruncateUnsafeNumberOrOddballToInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTrustedConstant = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TrustedConstant>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTurbofanStaticAssert = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<TurbofanStaticAssert>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUint32Constant = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Uint32Constant>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUint32ToNumber = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Uint32ToNumber>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUint32ToUint8Clamped = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<Uint32ToUint8Clamped>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeFloat64ToHoleyFloat64 =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<UnsafeFloat64ToHoleyFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeFloat64ToInt32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<UnsafeFloat64ToInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeHoleyFloat64ToFloat64 =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<UnsafeHoleyFloat64ToFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeHoleyFloat64ToInt32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<UnsafeHoleyFloat64ToInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeInt32ToUint32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<UnsafeInt32ToUint32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeNumberOrOddballToFloat64 =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<UnsafeNumberOrOddballToFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeNumberOrOddballToHoleyFloat64 =
    HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<UnsafeNumberOrOddballToHoleyFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeNumberToFloat64 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<UnsafeNumberToFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeSmiTagFloat64 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<UnsafeSmiTagFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeSmiTagHoleyFloat64 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<UnsafeSmiTagHoleyFloat64>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeSmiTagInt32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<UnsafeSmiTagInt32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeSmiTagIntPtr = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<UnsafeSmiTagIntPtr>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeSmiTagUint32 = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<UnsafeSmiTagUint32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeSmiUntag = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<UnsafeSmiUntag>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnwrapStringWrapper = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<UnwrapStringWrapper>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUpdateJSArrayLength = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<UpdateJSArrayLength>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyVirtualObject = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<VirtualObject>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyWeakMapPrototypeGet = HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<WeakMapPrototypeGet>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyPhi = HashKey<HashEqHash<Ptr<Phi>>, Ptr<Phi>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyPhi_2 = HashKey<HashEqHash<Ptr<ValueNode>>, Ptr<Phi>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyValueNode = HashKey<HashEqHash<Ptr<ValueNode>>, Ptr<ValueNode>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyVirtualObject_2 = HashKey<HashEqHash<Ptr<VirtualObject>>, Ptr<VirtualObject>, true, 0>;

#[cfg(feature = "unittests")]
pub type HashKeyStringBasicString = HashKey<StringHash, string, true, 0, Ptr<string>>;

#[cfg(feature = "unittests")]
pub type HashKeyFastTypeIdType = HashKey<hash::Hash<FastTypeIdType>, FastTypeIdType, true, 0>;

#[cfg(feature = "unittests")]
pub type HashKeyStringDictionaryEntry =
    HashKey<hash::Hash<DictionaryEntry<string>>, DictionaryEntry<string>, true, 0, Ptr<DictionaryEntry<string>>>;

#[cfg(feature = "unittests")]
pub type HashKeyI32Vector = HashKey<
    HashI32,
    DictionaryEntry<vector<i32, allocator<i32>>>,
    true,
    0,
    Ptr<DictionaryEntry<vector<i32, allocator<i32>>>>,
>;

#[cfg(feature = "unittests")]
pub type HashKeyU8Vector = HashKey<
    HashU8,
    DictionaryEntry<vector<u8, allocator<u8>>>,
    true,
    0,
    Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>,
>;

#[cfg(feature = "unittests")]
pub type HashKeyU16Vector = HashKey<
    HashU16,
    DictionaryEntry<vector<u16, allocator<u16>>>,
    true,
    0,
    Ptr<DictionaryEntry<vector<u16, allocator<u16>>>>,
>;

pub type HashKeyI32I32 = HashKey<hash::Hash<i32>, i32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyOpIndexPair = HashKey<hash::Hash<pair<OpIndex, i32>>, pair<OpIndex, i32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyPhiPair =
    HashKey<hash::Hash<pair<Ptr<Phi>, Ptr<BasicBlock>>>, pair<Ptr<Phi>, Ptr<BasicBlock>>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyValueNodePair =
    HashKey<hash::Hash<pair<Ptr<ValueNode>, Ptr<ValueNode>>>, pair<Ptr<ValueNode>, Ptr<ValueNode>>, true, 0>;

pub type HashKeyI8 = HashKey<hash::Hash<u8>, i8, true, 0>;

pub type HashKeyU8 = HashKey<hash::Hash<u8>, u8, true, 0>;

pub type HashKeyI32U32 = HashKey<hash::Hash<u32>, i32, true, 0>;

pub type HashKeyU32 = HashKey<hash::Hash<u32>, u32, true, 0>;

pub type HashKeyUsize = HashKey<hash::Hash<usize>, usize, true, 0>;

pub type HashKeyU16 = HashKey<hash::Hash<u16>, u16, true, 0>;

#[cfg(feature = "unittests")]
pub type HashKeySnapshotScopeId = HashKey<hash::Hash<SnapshotScopeId>, SnapshotScopeId, true, 0>;

pub type HashKeyWasmCodePointer = HashKey<hash::Hash<WasmCodePointer>, WasmCodePointer, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBlockIndex = HashKey<hash::Hash<BlockIndex>, BlockIndex, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyMemoryAddress = HashKey<hash::Hash<MemoryAddress>, MemoryAddress, true, 0, Ptr<MemoryAddress>>;

#[cfg(feature = "v8")]
pub type HashKeyOpIndex = HashKey<hash::Hash<OpIndex>, OpIndex, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStringV = HashKey<hash::Hash<V<String>>, V<String>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyNone = HashKey<hash::Hash<V<None_>>, V<None_>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyObjectField = HashKey<hash::Hash<ObjectField>, ObjectField, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBasePage = HashKey<hashing::hash<Ptr<BasePage>>, Ptr<BasePage>, false, 8>;

#[cfg(feature = "torque_base")]
pub type HashKeyUsizePair = HashKey<hashing::hash<pair<usize, Ptr<Symbol>>>, pair<usize, Ptr<Symbol>>, false, 8>;

#[cfg(feature = "torque_base")]
pub type HashKeyItem = HashKey<hashing::hash<Item>, Item, false, 8, Ptr<Item>>;

#[cfg(feature = "v8")]
pub type HashKeyCppGCManagedBase = HashKey<ObjectHasher, Tagged<CppGCManagedBase>, false, 8>;

#[cfg(feature = "v8")]
pub type HashKeyCppHeapExternalObject = HashKey<ObjectHasher, Tagged<CppHeapExternalObject>, false, 8>;

#[cfg(feature = "v8")]
pub type HashKeyExternalString = HashKey<ObjectHasher, Tagged<ExternalString>, false, 8>;

#[cfg(feature = "v8")]
pub type HashKeyJSObject = HashKey<ObjectHasher, Tagged<JSObject>, false, 8>;

#[cfg(feature = "v8")]
pub type HashKeyStringTagged = HashKey<ObjectHasher, Tagged<String>, false, 8>;

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> HashKey<HashEqHash<Ptr<T>>, Ptr<U>, true, 0> {
    #[inline]
    pub unsafe fn call(&self, seed: usize) -> usize
    where
        HashEqHash<Ptr<T>>: HashWithSeed_2<U, Ptr<U>>,
    {
        HashElement::<HashEqHash<Ptr<T>>, true, 0>::new(HashEqHash::<Ptr<T>> { _empty: 0, _of: PhantomData }, seed)
            .call::<U, U>(self.key)
    }
}

#[cfg(feature = "v8")]
impl<Key: Copy, T: Copy> HashKey<StringHash, Key, true, 0, T> {
    #[inline]
    pub unsafe fn call(&self, seed: usize) -> usize
    where
        HashWithSeed: HashStringHash<T, Key>,
    {
        HashElement::<StringHash, true, 0>::new(StringHash { _empty: 0 }, seed).call::<Key, _>(self.key)
    }
}

impl<T: Copy, Key: Copy, U: Copy> HashKey<hash::Hash<T>, Key, true, 0, U> {
    #[inline]
    pub unsafe fn call(&self, seed: usize) -> usize
    where
        HashElement<hash::Hash<T>, true, 0>: Call<U, Key>,
    {
        <HashElement<hash::Hash<T>, true, 0> as Call<U, Key>>::call(
            &HashElement::<hash::Hash<T>, true, 0>::new(hash::Hash::<T> { _empty: 0, _of: PhantomData }, seed),
            self.key,
        )
    }
}

impl<Key: Copy, T: Copy> HashKey<hashing::hash<Key>, Key, false, 8, Ptr<T>> {
    #[inline]
    pub unsafe fn call(&self, seed: usize) -> usize
    where
        HashElement<hashing::hash<Key>, false, 8>: Call<Ptr<T>, Key>,
    {
        <HashElement<hashing::hash<Key>, false, 8> as Call<Ptr<T>, Key>>::call(
            &HashElement::<hashing::hash<Key>, false, 8>::new(
                hashing::hash::<Key> { _empty: 0, _of: PhantomData },
                seed,
            ),
            self.key,
        )
    }
}

#[cfg(feature = "v8")]
impl<Key: Copy> HashKey<ObjectHasher, Key, false, 8> {
    #[inline]
    pub unsafe fn call(&self, seed: usize) -> usize
    where
        HashElement<ObjectHasher, false, 8>: Call<Key, Key>,
    {
        <HashElement<ObjectHasher, false, 8> as Call<Key, Key>>::call(
            &HashElement::<ObjectHasher, false, 8>::new(ObjectHasher { _empty: 0 }, seed),
            self.key,
        )
    }
}

impl<Hash: Copy, Key: Copy, const IS_ABSL: bool, const SEED_SHIFT: usize, T: Copy>
    HashKey<Hash, Key, IS_ABSL, SEED_SHIFT, T>
{
    /// Static version of the above to pass to type erased functions.
    #[inline]
    pub unsafe fn get_hash(data: Ptr<rt::c_void>, seed: usize) -> usize
    where
        Self: CallWithSeed,
    {
        <Self as CallWithSeed>::call(&data.cast::<Self>(), seed)
    }
}

pub trait Call<T, K>: Sized {
    unsafe fn call(&self, key: T) -> usize;
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> CallWithSeed for HashKey<HashEqHash<Ptr<T>>, Ptr<U>, true, 0>
where
    HashEqHash<Ptr<T>>: HashWithSeed_2<U, Ptr<U>>,
{
    #[inline(always)]
    unsafe fn call(&self, seed: usize) -> usize { <HashKey<HashEqHash<Ptr<T>>, Ptr<U>, true, 0>>::call(self, seed) }
}

#[cfg(feature = "v8")]
impl<Key: Copy, T: Copy> CallWithSeed for HashKey<StringHash, Key, true, 0, T>
where
    HashWithSeed: HashStringHash<T, Key>,
{
    #[inline(always)]
    unsafe fn call(&self, seed: usize) -> usize { HashKey::<StringHash, Key, true, 0, T>::call(self, seed) }
}

impl<T: Copy, Key: Copy, U: Copy> CallWithSeed for HashKey<hash::Hash<T>, Key, true, 0, U>
where
    HashElement<hash::Hash<T>, true, 0>: Call<U, Key>,
{
    #[inline(always)]
    unsafe fn call(&self, seed: usize) -> usize { HashKey::<hash::Hash<T>, Key, true, 0, U>::call(self, seed) }
}

#[cfg(feature = "unittests")]
rt::forward!(HashKey<StateHash, Ptr<DFAState>, false, 8> as CallWithSeed: call(&self, seed: usize) -> usize = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(HashKey<PrefilterHash, Ptr<Prefilter>, false, 8> as CallWithSeed: call(&self, seed: usize) -> usize = Self::call);

impl<Key: Copy, T: Copy> CallWithSeed for HashKey<hashing::hash<Key>, Key, false, 8, Ptr<T>>
where
    HashElement<hashing::hash<Key>, false, 8>: Call<Ptr<T>, Key>,
{
    #[inline(always)]
    unsafe fn call(&self, seed: usize) -> usize {
        HashKey::<hashing::hash<Key>, Key, false, 8, Ptr<T>>::call(self, seed)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(HashKeyUsizePair as CallWithSeed: call(&self, seed: usize) -> usize = Self::call_usize);
#[cfg(feature = "v8")]
rt::forward!(HashKey<HashMutablePage, Ptr<MutablePage>, false, 8> as CallWithSeed: call(&self, seed: usize) -> usize = Self::call);

#[cfg(feature = "v8")]
impl<Key: Copy> CallWithSeed for HashKey<ObjectHasher, Key, false, 8>
where
    HashElement<ObjectHasher, false, 8>: Call<Key, Key>,
{
    #[inline(always)]
    unsafe fn call(&self, seed: usize) -> usize { <HashKey<ObjectHasher, Key, false, 8>>::call(self, seed) }
}

pub trait CallWithSeed: Sized {
    unsafe fn call(&self, seed: usize) -> usize;
}

/// Variadic arguments equality function that ignore the rest of the arguments.
/// Useful for usage with policy traits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement<K1, KeyEqual, T = K1> {
    pub rhs: T,
    pub _of: PhantomData<(K1, KeyEqual)>,
}

#[cfg(feature = "unittests")]
pub type EqualElementString =
    EqualElement<DictionaryEntry<string>, equal_to<DictionaryEntry<string>>, Ptr<DictionaryEntry<string>>>;

#[cfg(feature = "unittests")]
pub type EqualElementI32 = EqualElement<
    DictionaryEntry<vector<i32, allocator<i32>>>,
    EqualToI32,
    Ptr<DictionaryEntry<vector<i32, allocator<i32>>>>,
>;

#[cfg(feature = "unittests")]
pub type EqualElementU8 = EqualElement<
    DictionaryEntry<vector<u8, allocator<u8>>>,
    EqualToU8,
    Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>,
>;

#[cfg(feature = "unittests")]
pub type EqualElementU16 = EqualElement<
    DictionaryEntry<vector<u16, allocator<u16>>>,
    EqualToU16,
    Ptr<DictionaryEntry<vector<u16, allocator<u16>>>>,
>;

#[cfg(feature = "torque_base")]
pub type EqualElementUsize = EqualElement<pair<usize, Ptr<Symbol>>, equal_to<pair<usize, Ptr<Symbol>>>>;

#[cfg(feature = "v8")]
pub type EqualElementOpIndex = EqualElement<pair<OpIndex, i32>, equal_to<pair<OpIndex, i32>>>;

#[cfg(feature = "v8")]
pub type EqualElementPhi = EqualElement<pair<Ptr<Phi>, Ptr<BasicBlock>>, equal_to<pair<Ptr<Phi>, Ptr<BasicBlock>>>>;

#[cfg(feature = "v8")]
pub type EqualElementValueNode =
    EqualElement<pair<Ptr<ValueNode>, Ptr<ValueNode>>, equal_to<pair<Ptr<ValueNode>, Ptr<ValueNode>>>>;

#[cfg(feature = "v8")]
pub type EqualElementString_2 = EqualElement<V<String>, equal_to<V<String>>>;

#[cfg(feature = "v8")]
pub type EqualElementNone = EqualElement<V<None_>, equal_to<V<None_>>>;

impl<K1: Copy> EqualElement<K1, equal_to<K1>> {
    #[inline]
    pub unsafe fn call<T: Copy>(&self, lhs: K1, p2: Ptr<K1>, p3: Ptr<T>) -> bool
    where
        equal_to<K1>: operator::Call<K1>,
    {
        return <equal_to<K1> as operator::Call<K1>>::call(
            &equal_to::<K1> { _empty: 0, _of: PhantomData },
            lhs,
            self.rhs,
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> EqualElement<Ptr<T>, HashEqEq<Ptr<U>>> {
    #[inline]
    pub unsafe fn call_ptr(&self, lhs: Ptr<U>, p2: Ptr<Ptr<U>>) -> bool
    where
        HashEqEq<Ptr<U>>: CallWithValue<U, T, Ptr<T>>,
    {
        return <HashEqEq<Ptr<U>> as CallWithValue<U, T, Ptr<T>>>::call(
            &HashEqEq::<Ptr<U>> { _empty: 0, _of: PhantomData },
            lhs,
            self.rhs,
        );
    }

    #[inline]
    pub unsafe fn call<V: Copy>(&self, lhs: Ptr<U>, p2: Ptr<Ptr<U>>, p3: Ptr<V>) -> bool
    where
        HashEqEq<Ptr<U>>: CallWithValue<U, T, Ptr<T>>,
    {
        return <HashEqEq<Ptr<U>> as CallWithValue<U, T, Ptr<T>>>::call(
            &HashEqEq::<Ptr<U>> { _empty: 0, _of: PhantomData },
            lhs,
            self.rhs,
        );
    }
}

impl<K1: Copy, T: Copy> EqualElement<K1, equal_to<K1>, T> {
    #[inline]
    pub unsafe fn call_ref(&self, lhs: T, p2: Ptr<K1>) -> bool
    where
        equal_to<K1>: operator::Call<T>,
    {
        return <equal_to<K1> as operator::Call<T>>::call(
            &equal_to::<K1> { _empty: 0, _of: PhantomData },
            lhs,
            self.rhs,
        );
    }
}

#[cfg(feature = "v8")]
impl EqualElement<Ptr<rt::c_void>, HashEqEq<Ptr<Isolate>>> {
    #[inline]
    pub unsafe fn call_isolate<T: Copy>(
        &self,
        lhs: Ptr<Isolate>,
        p2: Ptr<Ptr<Isolate>>,
        p3: Ptr<vector<T, allocator<T>>>,
    ) -> bool {
        return HashEqEq::<Ptr<Isolate>> { _empty: 0, _of: PhantomData }.call_ptrrtcvoid(lhs, self.rhs.p());
    }
}

#[cfg(feature = "v8")]
impl EqualElement<string_view, StringEq> {
    #[inline]
    pub unsafe fn call<T: Copy>(self, lhs: Ptr<string>, p2: Ptr<string>, p3: Ptr<T>) -> bool {
        return StringEq { _empty: 0 }.call(lhs.to_basic_string_view(), self.rhs);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> EqualElement<Tagged<T>, KeyEqualSafe> {
    #[inline]
    pub unsafe fn call(
        self,
        lhs: TaggedUnion<UnionCppGCManagedBase>,
        p2: Ptr<TaggedUnion<UnionCppGCManagedBase>>,
    ) -> bool {
        return KeyEqualSafe { _empty: 0 }
            .call(TaggedObject::from_tagged_impl(lhs.base.base), TaggedObject::from_tagged_impl(self.rhs.base.base));
    }
}

pub trait CallWithValue<T, U, B>: Sized {
    unsafe fn call(&self, a: Ptr<T>, b: B) -> bool;
}

impl<K1: Copy, T: Copy> CallWithLhsConst<K1, T, Ptr<K1>, Ptr<T>> for EqualElement<K1, equal_to<K1>>
where
    equal_to<K1>: operator::Call<K1>,
{
    #[inline(always)]
    unsafe fn call(&self, lhs: K1, p2: Ptr<K1>, p3: Ptr<T>) -> bool {
        <EqualElement<K1, equal_to<K1>>>::call::<T>(self, lhs, p2, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(EqualElement<i8, equal_to<u8>> as CallWithLhsJsObject<u8, Ptr<u8>>: call(self, lhs: u8, p2: Ptr<u8>) -> bool = Self::call_u8);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<Ptr<i8>, StringEq> as CallWithLhsString<Ptr<HeapEntry>, Ptr<Ptr<HeapEntry>>>: call(self, lhs: Ptr<string>, p2: Ptr<string>, p3: Ptr<Ptr<HeapEntry>>) -> bool = Self::call);

#[cfg(feature = "v8")]
impl<U: Copy, T: Copy> CallWithLhs<Ptr<U>, Ptr<U>, Ptr<Ptr<U>>> for EqualElement<Ptr<T>, HashEqEq<Ptr<U>>>
where
    HashEqEq<Ptr<U>>: CallWithValue<U, T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn call(&self, lhs: Ptr<U>, p2: Ptr<Ptr<U>>) -> bool {
        <EqualElement<Ptr<T>, HashEqEq<Ptr<U>>>>::call_ptr(self, lhs, p2)
    }
}

#[cfg(feature = "v8")]
impl<U: Copy, V: Copy, T: Copy> CallWithLhsConst<Ptr<U>, V, Ptr<Ptr<U>>, Ptr<V>>
    for EqualElement<Ptr<T>, HashEqEq<Ptr<U>>>
where
    HashEqEq<Ptr<U>>: CallWithValue<U, T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn call(&self, lhs: Ptr<U>, p2: Ptr<Ptr<U>>, p3: Ptr<V>) -> bool {
        <EqualElement<Ptr<T>, HashEqEq<Ptr<U>>>>::call::<V>(self, lhs, p2, p3)
    }
}

impl<T: Copy, K1: Copy> CallWithLhs<T, K1, Ptr<K1>> for EqualElement<K1, equal_to<K1>, T>
where
    equal_to<K1>: operator::Call<T>,
{
    #[inline(always)]
    unsafe fn call(&self, lhs: T, p2: Ptr<K1>) -> bool { EqualElement::<K1, equal_to<K1>, T>::call_ref(self, lhs, p2) }
}

#[cfg(feature = "unittests")]
rt::forward!(EqualElement<i32, equal_to<u32>> as CallWithLhsJsObject<u32, Ptr<u32>>: call(self, lhs: u32, p2: Ptr<u32>) -> bool = Self::call_u32);
#[cfg(feature = "unittests")]
rt::forward!(EqualElement<Ptr<DFAState>, StateEqual> as CallWithLhsJsObject<Ptr<DFAState>, Ptr<Ptr<DFAState>>>: call(self, lhs: Ptr<DFAState>, p2: Ptr<Ptr<DFAState>>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(EqualElement<Ptr<Prefilter>, PrefilterEqual> as CallWithLhsJsObject<Ptr<Prefilter>, Ptr<Ptr<Prefilter>>>: call(self, lhs: Ptr<Prefilter>, p2: Ptr<Ptr<Prefilter>>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(EqualElement<string, StringEq, Ptr<string>> as CallWithLhs<Ptr<string>, string, Ptr<string>>: call(&self, lhs: Ptr<string>, p2: Ptr<string>) -> bool = Self::call_string);
#[cfg(feature = "redline")]
rt::forward!(EqualElement<string, StringEq, Ptr<string>> as CallWithLhs<string_view, string_view, Ptr<string_view>>: call(&self, lhs: string_view, p2: Ptr<string_view>) -> bool = Self::call_string_view_ref);

#[cfg(feature = "v8")]
impl<T: Copy> CallWithLhsString<T, Ptr<T>> for EqualElement<string_view, StringEq> {
    #[inline(always)]
    unsafe fn call(&self, lhs: Ptr<string>, p2: Ptr<string>, p3: Ptr<T>) -> bool {
        <EqualElement<string_view, StringEq>>::call::<T>(*self, lhs, p2, p3)
    }
}

#[cfg(feature = "redline")]
rt::forward!(EqualElement<string_view, StringEq> as CallWithLhsStringView<string_view, Ptr<Binding>, Ptr<string_view>, Ptr<Ptr<Binding>>>: call(self, lhs: string_view, p2: Ptr<string_view>, p3: Ptr<Ptr<Binding>>) -> bool = Self::call_string_view);
#[cfg(feature = "redline")]
rt::forward!(EqualElement<string_view, StringEq> as CallWithLhsJsObject<string_view, Ptr<string_view>>: call(self, lhs: string_view, p2: Ptr<string_view>) -> bool = Self::call_string_view_ref);

#[cfg(feature = "v8")]
impl<T: Copy> CallWithLhsJsObject<TaggedUnion<UnionCppGCManagedBase>, Ptr<TaggedUnion<UnionCppGCManagedBase>>>
    for EqualElement<Tagged<T>, KeyEqualSafe>
{
    #[inline(always)]
    unsafe fn call(
        &self,
        lhs: TaggedUnion<UnionCppGCManagedBase>,
        p2: Ptr<TaggedUnion<UnionCppGCManagedBase>>,
    ) -> bool {
        <EqualElement<Tagged<T>, KeyEqualSafe>>::call(*self, lhs, p2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(EqualElement<TaggedHeapObject, KeyEqualSafe> as CallWithLhsStringView<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>, Ptr<TaggedHeapObject>, Ptr<SmallVector<TaggedHeapObject, 1>>>: call(self, lhs: TaggedHeapObject, p2: Ptr<TaggedHeapObject>, p3: Ptr<SmallVector<TaggedHeapObject, 1>>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<Tagged<String>, KeyEqualSafe> as CallWithLhsJsObject<Tagged<String>, Ptr<Tagged<String>>>: call(self, lhs: Tagged<String>, p2: Ptr<Tagged<String>>) -> bool = Self::call_string);

pub trait NewWithValue<Hash>: Sized {
    unsafe fn new(h: Hash, s: usize) -> Self;
}

/// Type erased function to apply `Fn` to data inside of the `slot`.
/// The data is expected to have type `T`.
pub unsafe fn type_erased_apply_to_slot_fn<Fn_: Copy, T: Copy, const IS_ABSL: bool, const SEED_SHIFT: usize>(
    fn_: Ptr<rt::c_void>,
    slot: Ptr<rt::c_void>,
    seed: usize,
) -> usize
where
    HashElement<Fn_, IS_ABSL, SEED_SHIFT>: NewWithValue<Fn_> + Call<T, T>,
{
    let f = fn_.cast::<Fn_>();
    <HashElement<Fn_, IS_ABSL, SEED_SHIFT> as Call<T, T>>::call(
        &<HashElement<Fn_, IS_ABSL, SEED_SHIFT> as NewWithValue<Fn_>>::new(*f, seed),
        *slot.cast::<T>(),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_0<Fn_: Copy, T: Copy>(
    fn_: Ptr<rt::c_void>,
    slot: Ptr<rt::c_void>,
    seed: usize,
) -> usize
where
    HashElement<Fn_, true, 0>: Call<Ptr<T>, T>,
{
    let f = fn_.cast::<Fn_>();
    <HashElement<Fn_, true, 0> as Call<Ptr<T>, T>>::call(&HashElement::<Fn_, true, 0>::new(*f, seed), slot.cast())
}

/// Type erased function to apply `Fn` to data inside of the `*slot_ptr`.
/// The data is expected to have type `T`.
pub unsafe fn type_erased_deref_and_apply_to_slot_fn<T: Copy>(
    fn_: Ptr<rt::c_void>,
    slot_ptr: Ptr<rt::c_void>,
    seed: usize,
) -> usize
where
    HashElement<hashing::hash<T>, false, 8>: Call<Ptr<T>, T>,
{
    let f = fn_.cast::<hashing::hash<T>>();
    // We use memcpy to avoid a strict-aliasing violation when this is called from
    // NodeHashMapPolicy::get_hash_slot_fn(). In that case, slot_ptr has type
    // `std::pair<const T, mapped_type>**`, which is not safe to dereference as
    // `const T**`. Note that it is safe to dereference `slot` afterwards because
    // `IsLayoutCompatible` guarantees that `std::pair<const T, mapped_type>` is
    // standard-layout.
    let slot: Ptr<T> = slot_ptr.cast::<Ptr<T>>().read_unaligned();
    <HashElement<hashing::hash<T>, false, 8> as Call<Ptr<T>, T>>::call(
        &HashElement::<hashing::hash<T>, false, 8>::new(*f, seed),
        slot,
    )
}
